<div align="center">

<img src="assets/icon_256x256.jpg" alt="Logo de OniAnvil" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Estudio de Pixel Art y Animación con Papel Cebolla (Onion-Skin) centrado en Atlas listos para juegos**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-ergonomía-clásica-35-temas-37-idiomas-y-recuperación-tras-fallos)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#primeros-pasos)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=es)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Probar OniAnvil en el navegador (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=es)** *(⚠️ Versión experimental: puede contener limitaciones de WebGL/WASM y errores)* • **[🌐 Sitio Web Oficial de Documentación](https://rbm13s.github.io/OniAnvil/es.html)**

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
**Español** •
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

## Tabla de contenidos

- [Introducción](#introducción)
- [Pilares principales de un vistazo](#pilares-principales-de-un-vistazo)
- [Capturas de pantalla y recorrido visual](#capturas-de-pantalla-y-recorrido-visual)
- [Referencia completa de herramientas (18 herramientas)](#referencia-completa-de-herramientas-18-herramientas)
- [Documentación funcional](#documentación-funcional)
  - [1. Arquitectura centrada en Atlas y almacenamiento abierto](#1-arquitectura-centrada-en-atlas-y-almacenamiento-abierto)
  - [2. Grupos de capas, 16 modos de fusión, máscaras de recorte y línea de tiempo](#2-grupos-de-capas-16-modos-de-fusión-máscaras-de-recorte-y-línea-de-tiempo)
  - [3. Vista previa en vivo en tiempo real y modo pantalla completa](#3-vista-previa-en-vivo-en-tiempo-real-y-modo-pantalla-completa)
  - [4. Papel cebolla (Onion Skinning) e interpolación de fotogramas](#4-papel-cebolla-onion-skinning-e-interpolación-de-fotogramas)
  - [5. Capa de referencia y rasterización de boceto a sprite](#5-capa-de-referencia-y-rasterización-de-boceto-a-sprite)
  - [6. Generadores procedurales de VFX y animaciones](#6-generadores-procedurales-de-vfx-y-animaciones)
  - [7. Selección de precisión, RotSprite y Scale2x](#7-selección-de-precisión-rotsprite-y-scale2x)
  - [8. Filtros de píxeles, efectos en vivo y menú Pluma experimental](#8-filtros-de-píxeles-efectos-en-vivo-y-menú-pluma-experimental)
  - [9. Gestión de paletas, aspectos de personaje y rampas de color](#9-gestión-de-paletas-aspectos-de-personaje-y-rampas-de-color)
  - [10. Empaquetado inteligente de atlas, intercambio .aseprite y exportación a motores](#10-empaquetado-inteligente-de-atlas-intercambio-aseprite-y-exportación-a-motores)
  - [11. Ergonomía clásica, 35 temas, 37 idiomas y recuperación tras fallos](#11-ergonomía-clásica-35-temas-37-idiomas-y-recuperación-tras-fallos)
  - [12. Estudio de Tilemaps y Tilesets](#12-estudio-de-tilemaps-y-tilesets)
  - [13. Servidor MCP de escritorio integrado (40 herramientas de IA y visión PNG)](#13-servidor-mcp-de-escritorio-integrado-40-herramientas-de-ia-y-visión-png)
- [Controles y atajos de teclado](#controles-y-atajos-de-teclado)
- [Primeros pasos](#primeros-pasos)
  - [Binarios independientes](#binarios-independientes)
  - [Compilar desde el código fuente](#compilar-desde-el-código-fuente)
- [Formato de archivo y arquitectura compañera](#formato-de-archivo-y-arquitectura-compañera)
- [Contribuir y agradecimientos](#contribuir-y-agradecimientos)
- [Licencia y exención de responsabilidad](#licencia-y-exención-de-responsabilidad)

---

## Introducción

**OniAnvil** (*de **Oni**on-Skinning + **Anvil** Sprite Forge*) es un estudio rápido y de código abierto para pixel art y animación de sprites escrito en Rust. Se ejecuta de forma nativa con aceleración por hardware (`wgpu`) en Windows, Linux y macOS Universal, así como sin instalación dentro de navegadores modernos mediante WebAssembly (`glow`).

La mayoría de los editores de sprites tratan la animación como capas aisladas que hay que aplanar, recortar y reempaquetar antes de llegar a un motor de juegos. **OniAnvil trabaja primero con el atlas:** la textura de la hoja de sprites (`atlas_rgba`) es la fuente principal de verdad. Fotogramas, grupos de capas, modos de fusión, etiquetas de animación, márgenes 9-slice y puntos de acción permanecen sincronizados con el atlas en todo momento.

## Pilares principales de un vistazo

- **Interfaz clásica y sin distracciones**: Distribución familiar (18 herramientas con iconos a la izquierda, lienzo en el centro, vista previa y paleta a la derecha, línea de tiempo multipista abajo), Modo Enfoque <kbd>Tab</kbd>, **Paleta de comandos** con búsqueda y personalización completa de atajos con detección de conflictos.
- **Rápido, ligero y en todas partes**: Inicio nativo instantáneo en Rust, renderizado incremental Pixel-Perfect, **Windows / Linux (`.tar.gz` y `.deb`) / macOS Universal / Navegador (WASM)**, **37 idiomas nativos** y **35 temas verificados WCAG AA**.
- **Papel cebolla e interpolación**: Transparencia multifotograma (tinte anterior/siguiente, caída de opacidad, bucle continuo) junto con **4 modos de interpolación** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Capa de referencia y rasterizador flexible de bocetos**: Calca referencias PNG/JPEG/WebP (`Píxeles 1:1`, escala, rotación, opacidad) o convierte arte conceptual/IA directamente en sprites nítidos con **7 modos de muestreo**, **10 algoritmos de tramado** y eliminación de fondo por Chroma Key.
- **Generadores procedurales de VFX, iluminación 2.5D y física**: **Generador de Fuego / VFX** en bucle perfecto (con seguimiento de Puntos de Acción), **Física de tela FX**, **Motor de luz y textura 2.5D** (mapas pintables de profundidad/brillo/inclinación y hasta 4 luces de color ajustadas a la paleta), **Partículas físicas con colisión de sprite**, **Texto píxel estilizado**, **Arco de corte**, *Destello de impacto*, *Estela*, *Auto-Reposo*, *Ciclo de color*, *Sombra de suelo* y **Desplazamiento con envoltura** con vista previa en vivo.
- **Estudio de Tilemaps y Tilesets**: Convierte capas de píxeles en tilemaps y viceversa, alterna entre los modos `Tiles` / `Píxeles` (editar los píxeles de un tile actualiza todas las instancias en vivo), voltea/rota pinceles de tiles (`H`/`V`/`90°`), deduplica tiles (`Fusionar duplicados` con coincidencia de simetría, `Eliminar no usados`) y exporta hojas de tileset o JSON.
- **Pila de capas pro, intercambio `.aseprite` y exportación WebM**: **Grupos de capas** anidados, **16 modos de fusión**, **máscaras de recorte**, **opacidad de celda** por fotograma, **importación y exportación** binaria `.aseprite` / `.ase`, **exportación de vídeo WebM** en Rust puro, deduplicación inteligente de atlas, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` y exportación por lotes `.zip`.
- **Servidor MCP de escritorio integrado (40 herramientas de IA)**: Servidor local Model Context Protocol `127.0.0.1:7842/mcp` con **40 herramientas**, **visión PNG**, puente en segundo plano, autenticación opcional con token Bearer y Deshacer/Rehacer completo para que agentes de IA (Claude, Cursor, Antigravity) inspeccionen, dibujen, animen y exporten sprites con seguridad.
- **Seguridad integrada**: **Autoguardado en segundo plano cada 45 s** sin bloqueos con recuperación tras fallos, escrituras atómicas `.png` + `.onianvil.json`, documentos en pestañas e **Historial visual** de Deshacer/Rehacer.

---

## Capturas de pantalla y recorrido visual

> 🎬 **Ver demos en vídeo en línea:** Los reproductores HTML5 interactivos para las 8 demos de flujo de trabajo, herramientas y generadores están disponibles en **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (o directamente en [`video/`](video)):
> [Flujo y Papel cebolla](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Convertir boceto en sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Interpolación](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Fuego VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Arco de corte](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Animaciones procedurales](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Mosaico 3×3 y Simetría](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Curva Bézier](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Lienzo principal y espacio de trabajo Studio
*Espacio de trabajo de píxeles de alto rendimiento con vista acelerada por hardware, línea de tiempo multipista, vista previa en tiempo real, muestras de paleta y barras de herramientas de precisión.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Espacio de trabajo Oscuro" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Espacio de trabajo Claro" width="950" />
</p>

<br/><br/>

### 2. Línea de tiempo de animación multipista
*Línea de tiempo multipista no lineal con filas de capas apiladas (`V1, V2...`), instancias de celdas enlazadas (`🔗`), multiplicadores de duración y etiquetas de animación codificadas por color.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Línea de tiempo Multipista" width="950" />
</p>

<br/><br/>

### 3. Herramientas de precisión y barra de acciones
*Conjunto completo de 18 herramientas de dibujo con modos de 1 y 2 columnas (`34×28` botones de icono con descripciones), junto a una barra contextual limpia para tamaño de pincel, Pixel-Perfect, bloquear alfa, simetría (Horiz., Vert., Cuádruple, Diagonal, 8×) y vistas.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Barra de acciones" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil Herramientas 2 columnas" />
</p>

<br/><br/>

### 4. Animación en vivo y vista previa en pantalla completa
*Panel dedicado de reproducción en vivo con filtrado por etiquetas, modos Inverso/Ping-Pong, FPS variables, controles de zoom/desplazamiento y modal de Vista previa en pantalla completa (`Ajustar` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Vista previa en vivo" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Zoom Vista previa en vivo" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Vista previa en pantalla completa" />
</p>

<br/><br/>

### 5. Gestión de paletas, intercambios y rampas de color
*Motor de color integral con cuadros de Primer plano/Fondo, generación automática de rampas de color entre dos puntos y aspectos de paleta con nombre.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Paleta e Intercambios" />
</p>

<br/><br/>

### 6. Calco de boceto de referencia y «Convertir boceto en sprite»
*Carga bocetos conceptuales o fotografías como capa inferior/superior con controles de transformación, muestreo inteligente con ajuste a paleta y papel cebolla multifotograma.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Boceto y Papel cebolla" />
</p>

<br/>

#### Convertir boceto en sprite (Rasterizador de Arte Conceptual e IA)
*Convierte bocetos de referencia e imágenes de IA directamente en sprites nítidos con 7 algoritmos de muestreo (Dominante, Mediana, Prioridad de contraste, Croma máx., Gaussiano, Promedio de área, Punto central), 10 modos de tramado (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Ruido azul, Líneas de escaneo) con protección de bordes, y eliminación de fondo Chroma Key (compatible con muestreo de sprite pixelado o boceto original).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Diálogo Convertir boceto en sprite" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Vista previa en vivo del boceto" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Modos de muestreo" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Modos de tramado" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Eliminación de fondo y ajuste de color" />
</p>

<br/><br/>

### 7. Puntos de pivote y puntos de acción de colisión
*Define el origen del sprite y puntos de juego personalizados con nombre (anclaje de arma, emisor de proyectiles, cabeza, pisada) mediante gizmos interactivos en el lienzo.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Pivote y Puntos de acción" />
</p>

<br/><br/>

### 8. Cortador de hojas, escalador 9-Grid y vista previa 9-Slice interactiva
*Detección automática de límites de sprites, configuración de márgenes UI 9-slice y vista previa interactiva de redimensionado 9-Slice con copia JSON en un clic.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Cortador de hojas" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil Editor 9-Slice" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Vista previa 9-Slice interactiva" />
</p>

<br/><br/>

### 9. Efectos en vivo y filtros de píxeles (con vista previa en directo)
*Todos los diálogos de efectos ofrecen vista previa en el lienzo, cuentagotas interactivos, Filtros de Píxeles (Curvas/Posterizar/Desaturar/Desmanchar) y cancelación no destructiva.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Filtros de píxeles" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Generador de contorno" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Reemplazar color" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Tono Saturación Contraste" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Filtro de matriz" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Adaptar a paleta" />
</p>

<br/><br/>

### 10. Generadores procedurales de VFX y animaciones
*Genera fuego/humo/plasma en bucle continuo con seguimiento de Punto de Acción, Destello de impacto / Estela / Auto-Reposo / Ciclo de color / Sombra de suelo, Arcos de corte y Desplazamiento con envoltura en vivo.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Generador de Fuego / VFX" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Generadores de animaciones procedurales" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Generador de arco de corte" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Desplazamiento con envoltura" />
</p>

<br/><br/>

### 11. Cuadrículas del lienzo y modos de fondo
*Cambia sin esfuerzo entre cuadrículas de píxeles, cuadrículas de mosaico, tablero oscuro, tablero claro y colores sólidos personalizados.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Cuadrícula y tablero oscuro" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Tablero claro" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Fondo sólido personalizado" />
</p>

<br/><br/>

### 12. Asistente de nuevo proyecto
*Configura dimensiones del lienzo, fotogramas, disposición de columnas y elige entre más de 20 paletas retro auténticas al crear un proyecto.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Asistente Nuevo proyecto" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Paletas de Nuevo proyecto" />
</p>

<br/><br/>

### 13. 35 Temas retro y modernos auténticos
*Incluye muestras de color estilo DaisyUI, desplegable compacto, Studio Oscuro, Studio Claro, fósforos CRT Ámbar/Verde/Cian, consolas retro (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) y temas de diseño.*
<p align="center">
  <img src="screenshots/themes.png" alt="Menú de Temas" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="Tema CRT Ámbar" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="Tema PSX" />
</p>

<br/><br/>

### 14. Sistema de menús, Paleta de comandos y Atajos configurables
*Menús superiores compactos alineados con iconos (`Archivo`, `Edición`, `Selección`, `Filtros`, `Pluma`, `Generar`, `Ver`, `Idioma`, `Ayuda`), Paleta de comandos con búsqueda, personalización de atajos con protección ante conflictos y hoja de atajos agrupada.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Menú Archivo" />
  <img src="screenshots/edit_menu.png" alt="Menú Edición" />
  <img src="screenshots/select_menu.png" alt="Menú Selección" />
  <img src="screenshots/filters_menu.png" alt="Menú Filtros" />
  <img src="screenshots/pen_menu.png" alt="Menú Pluma (Experimental)" />
  <img src="screenshots/generate_menu.png" alt="Menú Generar" />
  <img src="screenshots/view_menu.png" alt="Menú Ver" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Paleta de comandos" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Configurar atajos" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Ventana de ayuda de atajos de teclado" />
</p>

<br/><br/>

### 15. Redimensionado 9-Grid del lienzo (Anclaje)
*Cuadrícula direccional interactiva de 9 puntos (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) para expandir o recortar el lienzo fijando el contenido a cualquier cuadrante o al centro.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="Redimensionado 9-Grid del lienzo" />
</p>

<br/><br/>

### 16. Interpolación de animación y síntesis de movimiento
*Sintetiza fotogramas intermedios con 4 algoritmos especializados de movimiento (desplazamiento vectorial Pixel Flow, seguimiento de grupos Coherent Motion, Dither Morphing, Cross Dissolve) con vista previa de reproducción.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Diálogo de interpolación de fotogramas" />
</p>

</div>

---

## Referencia completa de herramientas (18 herramientas)

OniAnvil incluye 18 herramientas de precisión para dibujo, pinceles, formas, selección y metadatos. Los iconos usan el conjunto de código abierto **Font Awesome Free** *(Iconos: CC BY 4.0, Fuentes: SIL OFL 1.1)*.

| Herramienta | Icono | Atajo | Tamaño | Pixel-Perfect | Descripción |
|:---|:---:|:---:|:---:|:---:|:---|
| **Lápiz** | ✏️ | <kbd>B</kbd> | 1..32 px | Sí | Herramienta principal con limpieza incremental de esquinas **Pixel-Perfect**, pinceles de sello desde selección (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) y rotación de sello. |
| **Borrador** | 🧹 | <kbd>E</kbd> | 1..32 px | Sí | Borra píxeles hasta transparencia (`[0, 0, 0, 0]`), compatible con Pixel-Perfect en 1px y reemplazo de color con clic derecho. |
| **Cuentagotas** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | No | Clic izquierdo toma el color principal; clic derecho toma el color secundario del lienzo, capas o boceto. |
| **Bote de pintura** | 🪣 | <kbd>G</kbd> | N/A | No | Relleno BFS por cola con tolerancia de color configurable (`0..=255`) y límites de selección. |
| **Degradado** | 🌈 | <kbd>G</kbd> *(alternar)* | N/A | No | Degradados Lineal, Radial y Angular entre colores principal y secundario con preajustes y tramado Bayer. |
| **Línea** | 📏 | <kbd>L</kbd> | 1..16 px | No | Herramienta de línea Bresenham con vista previa en vivo y bloqueo de ejes a 45°/90° con <kbd>Mayús</kbd>. |
| **Curva** | 〰️ | <kbd>C</kbd> | 1..16 px | Sí | Curva Bézier cuadrática en 3 clics (compatible con Pixel-Perfect en 1px). |
| **Rectángulo** | ⬜ | <kbd>U</kbd> | 1..16 px | No | Rectángulos con contorno o rellenos. Mantén <kbd>Mayús</kbd> para un cuadrado 1:1. |
| **Elipse** | ⭕ | <kbd>O</kbd> | 1..16 px | No | Elipses y círculos de punto medio. Mantén <kbd>Mayús</kbd> para un círculo perfecto. |
| **Pincel de tramado** | 🏁 | <kbd>D</kbd> | 1..32 px | No | Pinta patrones de tramado en tablero alternando entre los colores frontal y de fondo. |
| **Herramienta de sombreado** | 🌓 | <kbd>S</kbd> | 1..32 px | No | Aclarado (Dodge) y oscurecimiento (Burn) incremental a lo largo de las rampas de la paleta activa. |
| **Aerógrafo** | 💨 | <kbd>Y</kbd> | 1..32 px | No | Rociado aleatorio de píxeles con densidad/radio ajustables y soporte para envoltura en mosaico. |
| **Dedo** | 👆 | <kbd>K</kbd> | 1..32 px | No | Difuminado de píxeles con alfa premultiplicado seguro, sin halos oscuros en los bordes. |
| **Dispersión** | ✨ | <kbd>J</kbd> | 1..32 px | No | Dispersa trazos de pincel o sellos personalizados capturados con variación y rotación. |
| **Selección rectangular** | ⬚ | <kbd>M</kbd> | N/A | No | Marco rectangular con hormigas en marcha, modificadores Añadir/Restar/Intersecar y arrastre para mover. |
| **Selección de lazo** | ➰ | <kbd>Q</kbd> | N/A | No | Lazo poligonal a mano alzada con relleno por línea de escaneo sobre bucles autointersecantes. |
| **Varita mágica** | 🪄 | <kbd>W</kbd> | N/A | No | Selección de color contiguo o global con tolerancia RGB ajustable. |
| **Punto de pivote** | 🎯 | <kbd>P</kbd> | N/A | No | Colocación interactiva del origen del sprite (`0..=fw`, `0..=fh`) y puntos de acción con nombre (`weapon`, `head`, `emitter`, etc.). |

---

## Documentación funcional

### 1. Arquitectura centrada en Atlas y almacenamiento abierto

En OniAnvil, el atlas maestro de texturas (`atlas_rgba`) representa la textura real de la hoja de sprites tal como la carga tu motor de juego:
- **Modo Fotograma (`1`)**: Se enfoca en un único fotograma activo mientras actualiza su celda en el atlas de inmediato.
- **Modo Atlas (`2`)**: Muestra toda la cuadrícula de la hoja de sprites para comprobar alineación y editar en lote.
- **Almacenamiento dual compañero**: Los proyectos se guardan como un `.png` estándar sin pérdida junto a un archivo ligero `.onianvil.json` que almacena grupos de capas, modos de fusión, etiquetas, multiplicadores, pivotes, márgenes 9-slice y aspectos de paleta.
- **Redimensionado 9-Grid, Reorganizar y Auto-Recorte**: Expande o recorta el lienzo anclado a 9 cuadrantes (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), redivide la cuadrícula o recorta bordes vacíos desde `Edición`.

### 2. Grupos de capas, 16 modos de fusión, máscaras de recorte y línea de tiempo

La línea de tiempo inferior combina pistas estilo NLE con controles profesionales de composición:
- **Grupos de capas y jerarquía**: Organiza capas en carpetas plegables con controles de sangría.
- **16 modos de fusión, máscaras de recorte y opacidad de celda**: Compón con Normal, Multiplicar, Trama, Superponer, Oscurecer, Aclarar, Sobreexponer color, Subexponer color, Luz fuerte, Luz suave, Diferencia, Exclusión, Tono, Saturación, Color y Luminosidad; recorta capas sobre la capa inferior; y ajusta la opacidad de celda por fotograma sin duplicar pistas.
- **Controles de pista y fotograma**: Visibilidad, bloqueo de edición, combinar hacia abajo, multiplicadores de espera (`2×`, `3×`), celdas enlazadas (`🔗`), etiquetas de animación por color (`idle`, `walk`, `attack`) y reproducción Adelante / Atrás / Ping-Pong (`1..=120` FPS).

### 3. Vista previa en vivo en tiempo real y modo pantalla completa

- **Panel de Vista previa en vivo**: Reproduce animaciones independientemente del zoom/desplazamiento del lienzo, con filtrado por etiquetas, velocidad variable, zoom/desplazamiento y fondos sincronizados (Tablero oscuro/claro, Color sólido o Magenta `#FF00FF`).
- **Vista previa en pantalla completa**: Modal sin distracciones para inspeccionar silueta y ritmo de animación a pantalla completa con `Ajustar` / zoom.

### 4. Papel cebolla (Onion Skinning) e interpolación de fotogramas

- **Papel cebolla avanzado**: Tinte independiente para fotogramas anteriores/siguientes, curvas de caída de opacidad configurables, envoltura en bucle entre el primer y último fotograma y vista rápida con <kbd>Espacio</kbd>.
- **Insertar fotogramas intermedios (Experimental)**: Sintetiza fotogramas intermedios entre dos poses clave usando **4 algoritmos de movimiento**:
  - **Pixel Flow** (trayectorias por vectores de desplazamiento),
  - **Coherent Motion** (seguimiento rígido de grupos preservando siluetas sólidas),
  - **Dither Morph** (transición ordenada Bayer),
  - **Cross Dissolve** (fusión alfa suave),
  con modos Bidireccional / Adelante / Atrás, alcance de capa activa o todas las capas y vista previa interactiva.

### 5. Capa de referencia y rasterización de boceto a sprite

- **Capa de referencia**: Carga referencias PNG, JPEG o WebP como capa inferior o superior con zoom, desplazamiento, rotación, opacidad, interruptor `Píxeles 1:1` y muestreo con cuentagotas ajustado a paleta.
- **Convertir boceto en sprite**: Convierte arte conceptual o imágenes de IA en sprites nítidos usando **7 modos de muestreo** (*Dominante*, *Mediana*, *Prioridad de contraste*, *Croma máx.*, *Gaussiano*, *Promedio de área*, *Punto central*), **10 algoritmos de tramado** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Ruido azul*, *Líneas de escaneo*) con protección de bordes, eliminación Chroma Key (relleno o global en origen pixelado o original) y ajuste de Contraste/Saturación.

### 6. Generadores procedurales de VFX y animaciones

- **Generador de Fuego / VFX**: Fuego, humo y plasma en bucle continuo con preajustes, tramado, deslizadores de viento/turbulencia, seguimiento de emisor por `Punto de Acción` y horneado en un clic a una capa nueva.
- **Física de tela FX**: Anima capas, banderas, estandartes, cabello y faldas con 5 preajustes, colocación interactiva de anclajes directamente en la vista previa, física de viento/ola/ráfaga, sombreado dinámico de pliegues, ajuste a paleta y horneado de bucles perfectos de `4/6/8/12/16` fotogramas.
- **Motor de luz y textura 2.5D**: Mapas de profundidad/relieve/inclinación autobiselados y pintables (`Elevado`, `Plano`, `Profundo`, `Brillo`, `Inclinación`), hasta **4 luces de color arrastrables** cuantificadas estrictamente a la paleta activa, 5 texturas procedurales de microrrelieve (`Piedra`, `Metal`, `Madera`, `Ladrillo`, `Escamas`) y horneado de bucles animados `Estático / Órbita / Barrido / Pulso`.
- **Generador de partículas físicas con colisión de sprite**: 6 preajustes (`Chispas`, `Lluvia`, `Nieve`, `Polvo`, `Slime`, `Brasas`), 4 emisores (`Punto`, `Línea`, `Círculo`, `Borde del sprite`), colisión de píxeles por subpasos y rebote según la normal de superficie contra siluetas opacas y el suelo, degradados de vida de 3 colores, ajuste a paleta y horneado en bucle continuo.
- **Texto píxel estilizado**: 3 fuentes bitmap integradas en Rust puro (`Clásica 5×7` con alfabeto latino y cirílico completo, `Compacta 3×5`, `Negrita 7×7`), 5 preajustes de estilo (`Oro Arcade`, `Diálogo RPG`, `Ciber Neón`, `Daño Pop`, `Piedra Tallada`), degradados con tramado Bayer 2×2, contornos, sombras paralelas y animación de onda opcional.
- **Generadores de animaciones procedurales**: Crea animaciones de *Destello de impacto*, *Estela*, *Auto-Reposo*, *Ciclo de color* y *Sombra de suelo* directamente en el atlas.
- **Generador de arco de corte**: Sintetiza arcos de armas cuerpo a cuerpo con barrido, grosor y desvanecimiento personalizables.
- **Desplazamiento con envoltura**: Desplaza píxeles horizontal/verticalmente con envoltura y vista previa en vivo para crear mosaicos sin costuras.

### 7. Selección de precisión, RotSprite y Scale2x

- **Suite de selección**: Marco rectangular, Lazo poligonal por línea de escaneo, Varita mágica, Expandir / Contraer / Borde (Círculo, Cuadrado, Rombo), Invertir, Eliminar y Copiar/Cortar/Pegar entre fotogramas.
- **Transformaciones seguras para píxeles**: Rotación a ángulo arbitrario mediante **RotSprite** o Vecino más cercano (<kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>R</kbd>) además de escalado **Scale2x** sin desenfoque.
- **Ergonomía del lienzo**: Bloquear alfa, volteo horizontal temporal (<kbd>Alt</kbd>+<kbd>F</kbd>), reglas y guías (<kbd>Ctrl</kbd>+<kbd>R</kbd>) y **simetría de 8 vías / diagonal** junto a envoltura en mosaico `3×3`, Horizontal y Vertical.

### 8. Filtros de píxeles, efectos en vivo y menú Pluma experimental

- **Filtros de píxeles**: Curvas (RGB + canales R/G/B), Posterizar, Desaturar (Luminancia Rec.709) y Desmanchar con vista previa en tiempo real.
- **Efectos en vivo**: Reemplazar color (<kbd>Mayús</kbd>+<kbd>R</kbd>) con cuentagotas de lienzo/paleta, Ajuste de color HSV (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Generador de contorno automático (Exterior/Interior, uniones Círculo/Cuadrado/Rombo), Matrices de convolución 3×3 (Desenfoque, Enfoque, Detección de bordes, Relieve) y Limpieza de píxeles sueltos en 1 clic.
- **Menú Pluma (Experimental)**: Menú superior separado para dinámica de presión de tableta (Tamaño / Opacidad), deslizador + entrada numérica de estabilizador de pincel y preajustes de pincel.

### 9. Gestión de paletas, aspectos de personaje y rampas de color

- **25+ Paletas integradas**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 y más.
- **Importación y Exportación**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) y muestras `.png`.
- **Aspectos de personaje (Intercambios) y Rampas**: Define aspectos con nombre (Predeterminado, Oro, Sombra, etc.) con remapeo instantáneo en todo el atlas, Adaptar a paleta con tramado y generación automática de rampas de 2 puntos.

### 10. Empaquetado inteligente de atlas, intercambio .aseprite y exportación a motores

- **Empaquetador inteligente de atlas**: Recorte de márgenes vacíos, tamaños Potencia de Dos (POT), extrusión de bordes (evita sangrado de textura), **omitir fotogramas vacíos** y **guardar fotogramas idénticos una sola vez** remapeando etiquetas y cortes con precisión.
- **Importación y Exportación binaria `.aseprite` / `.ase`**: Intercambio de capas, grupos, celdas enlazadas, modos de fusión, duraciones, etiquetas y cortes (8-bit indexado y RGBA).
- **Exportaciones para motores y recursos**: **Exportación de vídeo WebM** en Rust puro (codificador VP8 `.webm` con preajustes de calidad/escala/FPS), Godot 4 `SpriteFrames` (`.tres`), JSON estándar de hoja de sprites, `GIF` animado (con eliminación de fondo), `APNG` animado, `.ico` / `.cur` de Windows (con puntos de pivote), secuencia PNG `.zip` y **Exportación por lotes (.zip)** por etiqueta de animación, capa o partes 9-slice.
- **Cortador de hojas y 9-Slice interactivo**: Detecta límites automáticamente y prueba cajas UI escalables 9-slice con exportación JSON en 1 clic.

### 11. Ergonomía clásica, 35 temas, 37 idiomas y recuperación tras fallos

- **Paleta de comandos y Atajos personalizados**: Busca cualquier acción desde la Paleta de comandos, reasigna atajos con protección de conflictos y consulta todos en el modal agrupado de Atajos (<kbd>F1</kbd>).
- **Modo Enfoque y Multipestaña**: Oculta todos los paneles con <kbd>Tab</kbd>, trabaja en varios proyectos abiertos en pestañas y accede a archivos recientes desde la pantalla de inicio o `Archivo → Recientes`.
- **35 Temas y 37 Idiomas**: Studio Oscuro/Claro, Sistema (sincronización automática con línea de tiempo clara), terminales CRT y temas de consolas/PC retro — todos verificados WCAG AA — además de traducciones nativas completas en **37 idiomas**.
- **Autoguardado e Historial visual**: Autoguardado en segundo plano cada 45 segundos sin bloqueos con recuperación tras fallos, escrituras atómicas e Historial visual de Deshacer/Rehacer.

### 12. Estudio de Tilemaps y Tilesets

- **Conversión bidireccional de capas**: Convierte cualquier capa de píxeles en un tilemap de `8×8`, `16×16`, `24×24` o `32×32` y vuelve a hornearlo a píxeles (capa activa o nueva) con Deshacer completo.
- **Modos `Tiles` y `Píxeles` sincronizados en vivo**: Coloca, borra y selecciona tiles con transformaciones de `Volteo H`, `Volteo V` y `Rotar 90°` en `Modo Tiles`, o pinta píxeles individuales de un tile en `Modo Píxeles` para actualizar al instante todas sus instancias en todo el mapa.
- **Optimización y exportación de tilesets**: Deduplica tiles mediante **Fusionar duplicados** (detectando opcionalmente simetrías volteadas/rotadas), depura tiles sobrantes con **Eliminar no usados**, copia **JSON de Tilemap** compacto u hornea la **Hoja de Tileset** optimizada en una capa nueva.

### 13. Servidor MCP de escritorio integrado (40 herramientas de IA y visión PNG)

OniAnvil incluye un servidor local **Model Context Protocol (MCP)** integrado (`Ayuda → Servidor MCP (Agentes de IA)...`) en sus versiones de escritorio, permitiendo que agentes de IA de código y arte (Claude, Cursor, Antigravity y cualquier cliente MCP) inspeccionen, dibujen, animen, filtren y exporten proyectos de sprites abiertos de forma segura.

- **Local primero y seguro**: Se enlaza estrictamente a `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), desactivado por defecto, admite autenticación opcional con **token Bearer**, muestra un registro de auditoría en vivo de **Actividad reciente de agentes**, incluye un botón de 1 clic **Copiar JSON de configuración MCP**, ejecuta un puente en segundo plano para funcionar incluso sin foco en la ventana y envuelve cada herramienta modificadora en **Undo/Redo** completo.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Categoría | Cant. | Herramientas MCP implementadas |
|:---|:---:|:---|
| **Proyecto, navegación e historial** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Visión e inspección de píxeles** | 3 | `render_frame_png` *(imagen PNG base64)*, `render_spritesheet_png` *(atlas PNG base64)*, `get_frame_pixels` |
| **Primitivas de dibujo y cuadrícula de píxeles** | 6 | `set_pixels`, `draw_pixel_grid` *(arte ASCII por paleta)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Operaciones de fotogramas y transformaciones** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Capas y fusión** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(visibilidad, opacidad, modo de fusión, bloqueo)*, `move_layer`, `merge_layer_down` |
| **Paletas** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtros, FX procedurales e interpolación** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Pivote, sockets y exportación** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Controles y atajos de teclado

> [!NOTE]
> En macOS, usa **<kbd>Command (⌘)</kbd>** en todas partes donde se indica **<kbd>Ctrl</kbd>** abajo.

| Atajo | Herramienta / Acción | Descripción |
|:---|:---|:---|
| <kbd>B</kbd> | **Lápiz** | Dibujo de precisión de 1px con modo Pixel-Perfect opcional |
| <kbd>E</kbd> | **Borrador** | Borra píxeles devolviéndolos a transparencia |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Cuentagotas** | Toma un color de los píxeles del lienzo o boceto |
| <kbd>G</kbd> | **Bote de pintura / Degradado** | Alterna entre Bote de pintura y Degradado tramado |
| <kbd>L</kbd> | **Línea** | Dibuja líneas rectas con vista previa y ajuste Mayús |
| <kbd>C</kbd> | **Curva** | Herramienta de curva Bézier cuadrática en 3 clics |
| <kbd>U</kbd> | **Rectángulo** | Rectángulo y cuadrado geométrico (contorno/relleno) |
| <kbd>O</kbd> | **Elipse** | Elipse y círculo geométrico (contorno/relleno) |
| <kbd>D</kbd> | **Pincel de tramado** | Pinta patrones de matriz de tramado en tablero |
| <kbd>S</kbd> | **Herramienta de sombreado** | Aclarado / Oscurecimiento incremental en la rampa de paleta |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Aerógrafo / Dedo / Dispersión** | Rociado texturado, difuminado alfa-seguro y dispersión de sellos |
| <kbd>M</kbd> | **Selección rectangular** | Selección rectangular con hormigas en marcha |
| <kbd>Q</kbd> | **Selección de lazo** | Selección poligonal sólida a mano alzada |
| <kbd>W</kbd> | **Varita mágica** | Selecciona regiones de color contiguas |
| <kbd>P</kbd> | **Punto de pivote** | Posiciona el origen del sprite y puntos de acción |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Modo Enfoque / Voltear vista** | Oculta paneles laterales (<kbd>Tab</kbd>) o refleja el lienzo (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Intercambiar colores** | Intercambia los colores principal y secundario |
| <kbd>[</kbd> / <kbd>]</kbd> | **Tamaño del pincel** | Reduce / Aumenta el tamaño del pincel (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Copiar** | Copia los píxeles seleccionados al portapapeles |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Cortar** | Corta los píxeles seleccionados al portapapeles |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Pegar** | Pega píxeles del portapapeles en el fotograma activo |
| <kbd>Supr</kbd> / <kbd>Retroceso</kbd> | **Eliminar** | Limpia los píxeles dentro de la selección activa |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Seleccionar todo** | Selecciona todos los píxeles del fotograma activo |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Deseleccionar** | Limpia la máscara de selección activa |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Mayús</kbd> + <kbd>I</kbd> | **Invertir selección** | Invierte la máscara de selección activa |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Mayús</kbd> + <kbd>D</kbd> | **Duplicar fotograma** | Duplica el fotograma activo en la línea de tiempo |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Tamaño del lienzo** | Abre el modal 9-Grid de redimensionado y anclaje |
| <kbd>Intro</kbd> / <kbd>Ctrl</kbd>+<kbd>Espacio</kbd> | **Reproducir / Pausar** | Alterna la reproducción de la animación en la línea de tiempo |
| <kbd>Mayús</kbd> + <kbd>R</kbd> | **Reemplazar color** | Abre el modal Reemplazar color con vista previa |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Ajustar color** | Abre el modal HSV Tono / Saturación / Contraste |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Mayús</kbd> + <kbd>R</kbd> | **Rotación libre** | Abre el modal de rotación por ángulo arbitrario (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Deshacer** | Deshace el último trazo o acción de herramienta |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Mayús</kbd>+<kbd>Z</kbd> | **Rehacer** | Rehace la acción deshecha previamente |
| <kbd>Espacio</kbd> + Arrastrar / BCM | **Desplazar lienzo** | Desplazamiento suave e infinito por el lienzo |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Rueda / <kbd>+</kbd> / <kbd>-</kbd> | **Zoom** | Zoom nítido centrado en el cursor del ratón |
| <kbd>1</kbd> / <kbd>2</kbd> | **Modo de vista** | Alterna entre Vista Fotograma (<kbd>1</kbd>) y Vista Atlas (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Ajustar lienzo** | Centra automáticamente el fotograma activo en el área de trabajo |
| <kbd>F1</kbd> | **Ayuda** | Abre el modal de Atajos de teclado |

---

## Primeros pasos

### Binarios independientes

Descarga binarios precompilados autónomos desde **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** o instala mediante **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Descarga `OniAnvil-1.5.0-windows-x86_64.zip`, extrae y haz doble clic en `OniAnvil.exe`.
- **Linux**: Descarga `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portable) o instala el paquete Debian/Ubuntu `onianvil_1.5.0_amd64.deb`:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Descarga `OniAnvil-1.5.0-macos-universal.zip`, extrae y arrastra `OniAnvil.app` a la carpeta Aplicaciones. El binario universal funciona de forma nativa en Apple Silicon (M1/M2/M3/M4) e Intel.
- **Web**: Ejecuta directamente en tu navegador sin instalar nada: **[Abrir aplicación WebAssembly](https://rbm13s.github.io/OniAnvil/app/?lang=es)**.
  > [!WARNING]
  > La versión WebAssembly (navegador) tiene estado **Experimental**. Debido a restricciones del entorno aislado del navegador, diferencias WebGL/WebGPU y límites del portapapeles, pueden ocurrir pequeños fallos gráficos o cuellos de botella frente a la versión de escritorio nativa. Para trabajo en producción se recomiendan las compilaciones nativas.

---

### Compilar desde el código fuente

#### Requisitos previos
- **Cadena de herramientas Rust**: Instala Rust (se recomienda 1.88+) mediante [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Dependencias de compilación en Linux** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Compilar y ejecutar la versión nativa de escritorio
```bash
# Clonar el repositorio
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Ejecutar suite de pruebas
cargo test

# Compilar y ejecutar el binario release optimizado
cargo run --release
```

#### 2. Compilar la versión WebAssembly (mediante Trunk)
```bash
# Instalar destino wasm32 y compilador Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Iniciar servidor de desarrollo local con recarga en caliente
trunk serve

# Compilar archivos release optimizados en docs/app/
./build_wasm.sh        # En Linux/macOS
./build_wasm.ps1       # En Windows PowerShell
```

---

## Formato de archivo y arquitectura compañera

OniAnvil evita formatos binarios propietarios. Cada proyecto consta de dos archivos limpios y fáciles de controlar por versiones:

```
my_character/
├── my_character.png            # Hoja de sprites PNG estándar (abrible en cualquier motor)
└── my_character.onianvil.json  # Archivo compañero de metadatos
```

El archivo compañero `.onianvil.json` almacena:
- Configuración de cuadrícula del lienzo: dimensiones del fotograma, columnas, número de fotogramas.
- Jerarquías de capas: nombres de pistas, niveles de opacidad, visibilidad, estados de bloqueo.
- Etiquetas de animación: nombre, índices inicio/fin, dirección de reproducción (Adelante, Atrás, Ping-Pong), duraciones.
- Definiciones de paleta: muestras activas, variaciones de aspecto con nombre, índice de aspecto activo.
- Estado del boceto de referencia: ruta de imagen, escala, desplazamiento, rotación, opacidad, modo de capa.
- Puntos de pivote: puntos de acción personalizados, anclajes de armas y centros de colisión.

---

## Contribuir y agradecimientos

¡Las contribuciones, reportes de errores y propuestas de funciones son muy bienvenidos!
1. Haz un Fork del repositorio en GitHub.
2. Crea una rama de funcionalidad: `git checkout -b feature/my-new-feature`.
3. Confirma tus cambios: `git commit -am 'Add new pixel tool'`.
4. Sube la rama: `git push origin feature/my-new-feature`.
5. Abre un Pull Request.

### Agradecimientos
- Sprite de demostración inicial **"Cat 2D Pixel Art"** creado por **xzany** ([página del proyecto en itch.io](https://xzany.itch.io/cat-2d-pixel-art)).
- Construido con la fantástica biblioteca GUI **[egui](https://github.com/emilk/egui)** y el ecosistema gráfico **[wgpu](https://wgpu.rs/)**.
- Iconografía proporcionada por **[Font Awesome Free](https://fontawesome.com)** por @fontawesome (Iconos: CC BY 4.0, Fuentes: SIL OFL 1.1, Código: Licencia MIT).
- Las paletas retro seleccionadas incluyen **DB8**, **DB16** y **DB32** creadas por **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), y la clásica paleta **Windows 95 (256)**.

---

## Licencia y exención de responsabilidad

Este proyecto está licenciado bajo la **[Licencia MIT](../LICENSE)**. Eres libre de usar, modificar, distribuir e integrar OniAnvil en flujos de desarrollo de juegos comerciales y personales.

### Exención de garantía y limitación de responsabilidad
> [!IMPORTANT]
> **OniAnvil** se distribuye **de forma gratuita** **"TAL CUAL"** y **"SEGÚN DISPONIBILIDAD"**, sin garantías ni condiciones de ningún tipo, expresas o implícitas.
> 
> Bajo ninguna circunstancia los autores, titulares de derechos de autor o colaboradores serán responsables de ningún daño directo, indirecto, incidental, especial, ejemplar o consecuente (incluidos, entre otros, pérdida de datos, corrupción de archivos, fallos de hardware, pérdida de beneficios o interrupción del negocio) que surja del uso o la imposibilidad de usar este software. Asumes toda la responsabilidad y riesgo por usar este programa.
