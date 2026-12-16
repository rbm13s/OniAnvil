<div align="center">

<img src="assets/icon_256x256.jpg" alt="Logo OniAnvil" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Studio de Pixel Art & d'Animation en Pelure d'Oignon conçu autour d'Atlas prêts pour le jeu**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-ergonomie-classique-35-thèmes-37-langues--récupération-après-plantage)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#premiers-pas)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=fr)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Essayer OniAnvil dans le navigateur (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=fr)** *(⚠️ Version expérimentale : peut comporter des limitations WebGL/WASM et des bogues)* • **[🌐 Site officiel de documentation](https://rbm13s.github.io/OniAnvil/fr.html)**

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
**Français** •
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

## Table des matières

- [Introduction](#introduction)
- [Piliers principaux en un coup d'œil](#piliers-principaux-en-un-coup-dœil)
- [Captures d'écran et visite visuelle](#captures-décran-et-visite-visuelle)
- [Référence complète des outils (18 outils)](#référence-complète-des-outils-18-outils)
- [Documentation fonctionnelle](#documentation-fonctionnelle)
  - [1. Architecture centrée sur l'atlas et stockage ouvert](#1-architecture-centrée-sur-latlas-et-stockage-ouvert)
  - [2. Groupes de calques, 16 modes de fusion, masques d'écrêtage et chronologie](#2-groupes-de-calques-16-modes-de-fusion-masques-décrêtage-et-chronologie)
  - [3. Aperçu animé en temps réel et mode plein écran](#3-aperçu-animé-en-temps-réel-et-mode-plein-écran)
  - [4. Pelure d'oignon et interpolation d'images](#4-pelure-doignon-et-interpolation-dimages)
  - [5. Calque de référence et rastérisation de croquis en sprite](#5-calque-de-référence-et-rastérisation-de-croquis-en-sprite)
  - [6. Générateurs procéduraux de VFX et d'animations](#6-générateurs-procéduraux-de-vfx-et-danimations)
  - [7. Sélection de précision, RotSprite et Scale2x](#7-sélection-de-précision-rotsprite-et-scale2x)
  - [8. Filtres pixels, effets en direct et menu Stylet expérimental](#8-filtres-pixels-effets-en-direct-et-menu-stylet-expérimental)
  - [9. Gestion des palettes, variantes de personnages et dégradés](#9-gestion-des-palettes-variantes-de-personnages-et-dégradés)
  - [10. Empaquetage intelligent d'atlas, échange .aseprite et export moteur](#10-empaquetage-intelligent-datlas-échange-aseprite-et-export-moteur)
  - [11. Ergonomie classique, 35 thèmes, 37 langues et récupération après plantage](#11-ergonomie-classique-35-thèmes-37-langues-et-récupération-après-plantage)
  - [12. Studio Tilemap et Tileset](#12-studio-tilemap-et-tileset)
  - [13. Serveur MCP de bureau intégré (40 outils IA et vision PNG)](#13-serveur-mcp-de-bureau-intégré-40-outils-ia-et-vision-png)
- [Contrôles et raccourcis clavier](#contrôles-et-raccourcis-clavier)
- [Premiers pas](#premiers-pas)
  - [Binaires autonomes](#binaires-autonomes)
  - [Compiler depuis les sources](#compiler-depuis-les-sources)
- [Format de fichier et architecture compagnon](#format-de-fichier-et-architecture-compagnon)
- [Contribuer et remerciements](#contribuer-et-remerciements)
- [Licence et avertissement](#licence-et-avertissement)

---

## Introduction

**OniAnvil** (*de **Oni**on-Skinning + **Anvil** Sprite Forge*) est un studio rapide et open-source de pixel art et d'animation de sprites écrit en Rust. Il s'exécute nativement avec accélération matérielle (`wgpu`) sous Windows, Linux et macOS Universal, ainsi que sans installation dans les navigateurs modernes via WebAssembly (`glow`).

La plupart des éditeurs de sprites traitent l'animation comme des calques isolés qu'il faut aplatir, découper et rempaqueter avant qu'ils n'atteignent un moteur de jeu. **OniAnvil fonctionne « atlas d'abord » :** la texture de la feuille de sprites (`atlas_rgba`) est la source de vérité principale. Images, groupes de calques, modes de fusion, balises d'animation, marges 9-slice et points d'action restent synchronisés avec l'atlas à tout moment.

## Piliers principaux en un coup d'œil

- **Interface classique et sans distraction** : Disposition familière (18 outils par icône à gauche, toile au centre, aperçu en direct et palette à droite, chronologie multipiste en bas), mode Focus <kbd>Tab</kbd>, **Palette de commandes** avec recherche et personnalisation complète des raccourcis avec détection de conflits.
- **Rapide, léger et partout** : Démarrage natif instantané en Rust, rendu incrémental Pixel-Perfect, **Windows / Linux (`.tar.gz` & `.deb`) / macOS Universal / Navigateur (WASM)**, **37 langues natives** et **35 thèmes vérifiés WCAG AA**.
- **Pelure d'oignon et interpolation** : Images fantômes multi-images (teinte précédente/suivante, atténuation d'opacité, bouclage) associées à **4 modes d'interpolation** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Calque de référence et rastériseur de croquis** : Décalquez des références PNG/JPEG/WebP (`Pixels 1:1`, échelle, rotation, opacité) ou convertissez des concepts/images IA en sprites nets grâce à **7 modes d'échantillonnage**, **10 algorithmes de tramage** et suppression d'arrière-plan par incrustation Chroma Key.
- **Générateurs procéduraux de VFX, éclairage 2.5D et physique** : **Générateur de Feu / VFX** en boucle parfaite (avec suivi des points d'action), **Physique de tissu FX**, **Moteur de lumière et texture 2.5D** (cartes de profondeur/lueur/inclinaison peignables et jusqu'à 4 lumières colorées calées sur la palette), **Particules physiques à collision de sprite**, **Texte pixel stylisé**, **Arc d'attaque**, *Flash d'impact*, *Image rémanente*, *Inactivité auto*, *Cycle de couleurs*, *Ombre au sol* et **Décalage avec bouclage** en aperçu direct.
- **Studio Tilemap et Tileset** : Convertissez des calques de pixels en tilemaps et inversement, basculez entre les modes `Tuiles` / `Pixels` (modifier les pixels d'une tuile met à jour toutes ses instances en direct), retournez/pivotez les pinceaux de tuiles (`H`/`V`/`90°`), dédupliquez les tuiles (`Fusionner les doublons` avec détection de symétrie, `Supprimer les inutilisées`) et exportez des planches de tileset ou du JSON.
- **Pile de calques pro, échange `.aseprite` et export WebM** : **Groupes de calques** imbriqués, **16 modes de fusion**, **masques d'écrêtage**, **opacité de cellule** par image, **import et export** binaires `.aseprite` / `.ase`, **export vidéo WebM** pur Rust, déduplication intelligente d'atlas, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` et export par lot `.zip`.
- **Serveur MCP de bureau intégré (40 outils IA)** : Serveur local Model Context Protocol `127.0.0.1:7842/mcp` avec **40 outils**, **vision PNG**, pont en arrière-plan, authentification optionnelle par jeton Bearer et Annuler/Rétablir complet permettant aux agents IA (Claude, Cursor, Antigravity) d'inspecter, dessiner, animer et exporter vos sprites en toute sécurité.
- **Sécurité intégrée** : **Sauvegarde automatique non bloquante toutes les 45 s** avec récupération après plantage, écritures atomiques `.png` + `.onianvil.json`, documents multi-onglets et **Historique visuel** Annuler/Rétablir.

---

## Captures d'écran et visite visuelle

> 🎬 **Regarder les démos vidéo en ligne :** Les lecteurs HTML5 interactifs pour les 8 démos de flux de travail, d'outils et de générateurs sont disponibles sur **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (ou directement dans [`video/`](video)) :
> [Flux & Pelure d'oignon](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Convertir croquis en sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Interpolation](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Feu VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Arc d'attaque](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Animations procédurales](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Mosaïque 3×3 & Symétrie](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Courbe de Bézier](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Toile principale et espace de travail Studio
*Espace de travail pixel haute performance avec vue accélérée matériellement, chronologie multipiste, aperçu en direct, nuancier de palette et barres d'outils précises.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Espace de travail Sombre" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Espace de travail Clair" width="950" />
</p>

<br/><br/>

### 2. Chronologie d'animation multipiste
*Chronologie multipiste non linéaire avec rangées de calques empilées (`V1, V2...`), instances de cellules liées (`🔗`), multiplicateurs de maintien et balises d'animation colorées.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Chronologie Multipiste" width="950" />
</p>

<br/><br/>

### 3. Outils de précision et barre d'actions
*Suite complète de 18 outils de dessin avec modes 1 colonne et 2 colonnes (`34×28` boutons icônes avec infobulles), accompagnée d'une barre contextuelle épurée pour la taille du pinceau, Pixel-Perfect, verrouillage alpha, symétrie (Horiz., Vert., Quad, Diagonale, 8×) et bascules d'affichage.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Barre d'actions" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil Outils 2 colonnes" />
</p>

<br/><br/>

### 4. Animation en direct et aperçu plein écran
*Panneau de lecture en direct avec filtrage par balise, modes Inversé/Ping-Pong, FPS variable, contrôles de zoom/défilement et fenêtre modale d'aperçu plein écran (`Ajuster` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Aperçu en direct" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Zoom Aperçu en direct" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Aperçu plein écran du sprite" />
</p>

<br/><br/>

### 5. Gestion des palettes, variantes et dégradés
*Moteur colorimétrique complet avec sélecteurs Premier plan / Arrière-plan, génération automatique de dégradés à deux points et variantes nommées de palette.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Palette et Variantes" />
</p>

<br/><br/>

### 6. Calque de croquis et « Convertir croquis en sprite » avancé
*Chargez des croquis de concept ou des photos en calque inférieur/supérieur avec contrôles de transformation, échantillonnage intelligent avec alignement sur la palette et pelure d'oignon multi-images.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Croquis et Pelure d'oignon" />
</p>

<br/>

#### Convertir croquis en sprite (Rastériseur Concept & Art IA)
*Convertissez directement des croquis de référence et images IA en sprites pixel nets grâce à 7 algorithmes d'échantillonnage (Dominant, Médian, Priorité au contraste, Chroma max, Gaussien, Moyenne de zone, Point central), 10 modes de tramage (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Bruit bleu, Lignes de balayage) avec protection des contours, et suppression d'arrière-plan par Chroma Key (échantillonnage sur sprite pixelisé ou croquis d'origine).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Fenêtre Convertir croquis en sprite" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Aperçu en direct de la conversion" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Modes d'échantillonnage" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Modes de tramage" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Suppression du fond et réglage des couleurs" />
</p>

<br/><br/>

### 7. Points de pivot et points d'action
*Définissez l'origine du sprite et des points de jeu nommés personnalisés (ancrage d'arme, émetteur de projectile, tête, pas) avec gizmos interactifs sur la toile.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Pivot et Points d'action" />
</p>

<br/><br/>

### 8. Découpeur de feuille, grille 9-Slice et aperçu interactif
*Détection automatique des limites de sprites, configuration des marges UI 9-slice et aperçu interactif de redimensionnement 9-Slice avec copie JSON en un clic.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Découpeur de feuille" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil Éditeur 9-Slice" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Aperçu 9-Slice interactif" />
</p>

<br/><br/>

### 9. Effets en direct et filtres pixels (avec aperçu en direct)
*Tous les dialogues d'effets incluent un aperçu direct sur la toile, des pipettes interactives, des Filtres Pixels (Courbes/Postériser/Désaturer/Détacher) et une annulation non destructive.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Filtres pixels" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Générateur de contour" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Remplacer la couleur" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Teinte Saturation Contraste" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Filtre matriciel" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Adapter à la palette" />
</p>

<br/><br/>

### 10. Générateurs procéduraux de VFX et d'animations
*Générez feu/fumée/plasma en boucle continue avec suivi des points d'action, Flash d'impact / Image rémanente / Inactivité auto / Cycle de couleurs / Ombre au sol, Arcs d'attaque et Décalage avec bouclage.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Générateur Feu / VFX" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Générateurs d'animations procédurales" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Générateur d'arc d'attaque" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Décalage avec bouclage" />
</p>

<br/><br/>

### 11. Grilles de toile et modes d'arrière-plan
*Basculez facilement entre grille de pixels, grille de tuiles, damier sombre, damier clair et couleurs unies personnalisées.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Grille et damier sombre" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Damier clair" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Arrière-plan uni personnalisé" />
</p>

<br/><br/>

### 12. Assistant de nouveau projet
*Configurez les dimensions de la toile, le nombre d'images, la disposition des colonnes et choisissez parmi plus de 20 palettes rétro authentiques dès la création.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Assistant Nouveau projet" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Palettes du Nouveau projet" />
</p>

<br/><br/>

### 13. 35 Thèmes rétro et modernes authentiques
*Inclut des pastilles de couleur façon DaisyUI, un menu déroulant compact, Studio Sombre, Studio Clair, phosphores CRT Ambre/Vert/Cyan, consoles rétro (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) et thèmes design.*
<p align="center">
  <img src="screenshots/themes.png" alt="Menu Thèmes" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="Thème CRT Ambre" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="Thème PSX" />
</p>

<br/><br/>

### 14. Système de menus, Palette de commandes et Raccourcis configurables
*Menus supérieurs compacts alignés par icônes (`Fichier`, `Édition`, `Sélection`, `Filtres`, `Stylet`, `Générer`, `Affichage`, `Langue`, `Aide`), Palette de commandes avec recherche, personnalisation complète des raccourcis avec protection contre les conflits et aide-mémoire groupé sur un seul écran.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Menu Fichier" />
  <img src="screenshots/edit_menu.png" alt="Menu Édition" />
  <img src="screenshots/select_menu.png" alt="Menu Sélection" />
  <img src="screenshots/filters_menu.png" alt="Menu Filtres" />
  <img src="screenshots/pen_menu.png" alt="Menu Stylet (Expérimental)" />
  <img src="screenshots/generate_menu.png" alt="Menu Générer" />
  <img src="screenshots/view_menu.png" alt="Menu Affichage" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Palette de commandes" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Configurer les raccourcis" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Fenêtre d'aide des raccourcis clavier" />
</p>

<br/><br/>

### 15. Redimensionnement 9-Grille de la toile (Ancrage)
*Grille directionnelle interactive à 9 points (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) pour agrandir ou rogner la toile tout en ancrant le contenu sur n'importe quel quadrant ou au centre.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="Redimensionnement 9-Grille de la toile" />
</p>

<br/><br/>

### 16. Interpolation d'images et synthèse de mouvement
*Synthétisez des images intermédiaires grâce à 4 algorithmes de mouvement spécialisés (Pixel Flow par vecteurs, Coherent Motion par grappes rigides, Dither Morphing, Cross Dissolve) avec aperçu de lecture en direct.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Fenêtre d'interpolation d'images" />
</p>

</div>

---

## Référence complète des outils (18 outils)

OniAnvil inclut 18 outils de précision pour le dessin, le pinceau, les formes, la sélection et les métadonnées. Les icônes utilisent la suite open-source **Font Awesome Free** *(Icônes : CC BY 4.0, Polices : SIL OFL 1.1)*.

| Outil | Icône | Raccourci | Taille | Pixel-Perfect | Description |
|:---|:---:|:---:|:---:|:---:|:---|
| **Crayon** | ✏️ | <kbd>B</kbd> | 1..32 px | Oui | Outil de dessin principal avec nettoyage incrémental des coins **Pixel-Perfect**, tampons personnalisés depuis sélection (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) et rotation de tampon. |
| **Gomme** | 🧹 | <kbd>E</kbd> | 1..32 px | Oui | Efface les pixels vers la transparence (`[0, 0, 0, 0]`), prend en charge Pixel-Perfect à 1px et le remplacement de couleur par clic droit. |
| **Pipette** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Non | Clic gauche prélève la couleur principale ; clic droit prélève la couleur secondaire depuis la toile, les calques ou le croquis. |
| **Remplissage** | 🪣 | <kbd>G</kbd> | N/A | Non | Remplissage par propagation (BFS) avec tolérance de couleur réglable (`0..=255`) et respect de la sélection. |
| **Dégradé** | 🌈 | <kbd>G</kbd> *(basculer)* | N/A | Non | Dégradés Linéaire, Radial et Angulaire entre couleurs principale et secondaire avec préréglages et tramage Bayer. |
| **Ligne** | 📏 | <kbd>L</kbd> | 1..16 px | Non | Outil ligne de Bresenham avec aperçu en direct et verrouillage d'axes 45°/90° via <kbd>Maj</kbd>. |
| **Courbe** | 〰️ | <kbd>C</kbd> | 1..16 px | Oui | Courbe de Bézier quadratique en 3 clics (Pixel-Perfect pris en charge à 1px). |
| **Rectangle** | ⬜ | <kbd>U</kbd> | 1..16 px | Non | Rectangles avec contour ou pleins. Maintenez <kbd>Maj</kbd> pour un carré 1:1. |
| **Ovale / Ellipse** | ⭕ | <kbd>O</kbd> | 1..16 px | Non | Ellipses et cercles par algorithme du point milieu. Maintenez <kbd>Maj</kbd> pour un cercle parfait. |
| **Pinceau de tramage** | 🏁 | <kbd>D</kbd> | 1..32 px | Non | Peint des motifs de tramage en damier alternant les couleurs de premier plan et d'arrière-plan. |
| **Outil d'ombrage** | 🌓 | <kbd>S</kbd> | 1..32 px | Non | Éclaircissement (Dodge) et assombrissement (Burn) incrémentaux le long des dégradés de la palette active. |
| **Aérographe** | 💨 | <kbd>Y</kbd> | 1..32 px | Non | Pulvérisation aléatoire de pixels avec densité/rayon réglables et prise en charge du bouclage en mosaïque. |
| **Doigt** | 👆 | <kbd>K</kbd> | 1..32 px | Non | Mélange et étalement de pixels en alpha prémultiplié, sans halos sombres sur les bords. |
| **Dispersion** | ✨ | <kbd>J</kbd> | 1..32 px | Non | Disperse des touches de pinceau ou des tampons personnalisés capturés avec gigue et rotation. |
| **Sélection rectangulaire** | ⬚ | <kbd>M</kbd> | N/A | Non | Cadre de sélection avec fourmis animées, modes Ajouter/Soustraire/Intersection et déplacement par glisser. |
| **Sélection lasso** | ➰ | <kbd>Q</kbd> | N/A | Non | Lasso polygonal à main levée avec remplissage par ligne de balayage sur les boucles auto-intersectantes. |
| **Baguette magique** | 🪄 | <kbd>W</kbd> | N/A | Non | Sélection de couleurs contiguës ou globales avec tolérance RVB réglable. |
| **Point de pivot** | 🎯 | <kbd>P</kbd> | N/A | Non | Placement interactif de l'origine du sprite (`0..=fw`, `0..=fh`) et des points d'action nommés (`weapon`, `head`, `emitter`, etc.). |

---

## Documentation fonctionnelle

### 1. Architecture centrée sur l'atlas et stockage ouvert

Dans OniAnvil, l'atlas de texture maître (`atlas_rgba`) représente la véritable feuille de sprites telle qu'elle est chargée par votre moteur de jeu :
- **Mode Image (`1`)** : Se concentre sur une seule image d'animation active tout en mettant immédiatement à jour sa cellule dans l'atlas.
- **Mode Atlas (`2`)** : Affiche toute la grille de la feuille de sprites pour les vérifications d'alignement et les éditions par lot.
- **Double stockage compagnon** : Les projets sont enregistrés sous forme de feuille de sprites `.png` sans perte accompagnée d'un fichier `.onianvil.json` léger stockant groupes de calques, modes de fusion, balises, multiplicateurs de maintien, pivots, marges 9-slice et variantes de palette.
- **Redimensionnement 9-Grille, Réorganisation & Recadrage auto** : Agrandissez ou rognez la toile ancrée sur 9 quadrants (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), redécoupez la grille ou supprimez les bords vides depuis `Édition`.

### 2. Groupes de calques, 16 modes de fusion, masques d'écrêtage et chronologie

La chronologie inférieure associe des pistes façon montage non linéaire à des contrôles de compositing professionnels :
- **Groupes de calques et hiérarchie** : Organisez vos calques dans des dossiers repliables avec contrôles de retrait.
- **16 modes de fusion, masques d'écrêtage et opacité de cellule** : Fusionnez avec Normal, Produit, Superposition, Incrustation, Obscurcir, Éclaircir, Densité couleur -, Densité couleur +, Lumière crue, Lumière tamisée, Différence, Exclusion, Teinte, Saturation, Couleur et Luminosité ; écrêtez sur le calque inférieur ; et réglez l'opacité de cellule par image sans dupliquer les pistes.
- **Contrôles de piste et d'image** : Visibilité, verrouillage d'édition, fusion vers le bas, multiplicateurs de maintien (`2×`, `3×`), cellules liées (`🔗`), balises d'animation colorées (`idle`, `walk`, `attack`) et lecture Avant / Arrière / Ping-Pong (`1..=120` FPS).

### 3. Aperçu animé en temps réel et mode plein écran

- **Panneau Aperçu en direct** : Lit les animations indépendamment du zoom/déplacement de la toile, avec filtrage par balise, vitesse variable, zoom/défilement et arrière-plans synchronisés (Damier sombre/clair, Couleur unie ou Magenta `#FF00FF`).
- **Aperçu plein écran du sprite** : Fenêtre modale dédiée pour inspecter la silhouette et le rythme d'animation en plein écran avec `Ajuster` / zoom.

### 4. Pelure d'oignon et interpolation d'images

- **Pelure d'oignon avancée** : Teinte indépendante des images précédentes/suivantes, courbes d'atténuation d'opacité configurables, bouclage entre la première et la dernière image et aperçu rapide via <kbd>Espace</kbd>.
- **Insérer des images intermédiaires (Expérimental)** : Synthétisez des images intermédiaires entre deux poses clés via **4 algorithmes de mouvement** :
  - **Pixel Flow** (trajectoires par vecteurs de déplacement),
  - **Coherent Motion** (suivi de grappes rigides préservant les silhouettes),
  - **Dither Morph** (transition ordonnée de Bayer),
  - **Cross Dissolve** (fondu alpha doux),
  avec modes Bidirectionnel / Avant / Arrière, portée calque actif ou tous les calques et aperçu interactif.

### 5. Calque de référence et rastérisation de croquis en sprite

- **Calque de référence** : Chargez des références PNG, JPEG ou WebP en sous-calque ou sur-calque avec zoom, décalage, rotation, opacité, bascule `Pixels 1:1` et pipette avec alignement sur palette.
- **Convertir croquis en sprite** : Transformez concepts ou images IA en sprites nets avec **7 modes d'échantillonnage** (*Dominant*, *Médian*, *Priorité au contraste*, *Chroma max*, *Gaussien*, *Moyenne de zone*, *Point central*), **10 algorithmes de tramage** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Bruit bleu*, *Lignes de balayage*) avec protection des contours, suppression d'arrière-plan Chroma Key (remplissage ou global sur source pixelisée ou originale) et réglage Contraste/Saturation.

### 6. Générateurs procéduraux de VFX et d'animations

- **Générateur Feu / VFX** : Feu, fumée et plasma en boucle continue avec préréglages, tramage, curseurs de vent/turbulence, suivi d'émetteur sur `Point d'action` et cuisson en un clic sur un nouveau calque.
- **Physique de tissu FX** : Animez capes, drapeaux, bannières, cheveux et jupes avec 5 préréglages, placement interactif d'épingles directement sur l'aperçu, physique de vent/vague/rafale, ombrage dynamique des plis, alignement sur la palette et cuisson en boucle parfaite de `4/6/8/12/16` images.
- **Moteur de lumière et texture 2.5D** : Cartes de profondeur/relief/inclinaison auto-biseautées et peignables (`Relevé`, `Plat`, `Profond`, `Lueur`, `Inclinaison`), jusqu'à **4 lumières colorées déplaçables** strictement quantifiées sur la palette active, 5 textures de micro-relief procédurales (`Pierre`, `Métal`, `Bois`, `Brique`, `Écailles`) et cuisson en boucle animée `Statique / Orbite / Balayage / Impulsion`.
- **Générateur de particules physiques à collision de sprite** : 6 préréglages (`Étincelles`, `Pluie`, `Neige`, `Poussière`, `Slime`, `Braises`), 4 émetteurs (`Point`, `Ligne`, `Cercle`, `Bord du sprite`), collision pixel par sous-étapes et rebond selon la normale de surface contre les silhouettes opaques et le sol, dégradés de vie à 3 couleurs, alignement palette et cuisson en boucle sans couture.
- **Texte pixel stylisé** : 3 polices bitmap pur Rust intégrées (`Classique 5×7` avec Latin et Cyrillique complets, `Compact 3×5`, `Gras 7×7`), 5 préréglages de style (`Or Arcade`, `Dialogue RPG`, `Cyber Néon`, `Dégâts Pop`, `Pierre Gravée`), dégradés avec tramage Bayer 2×2, contours, ombres portées et animation de vague optionnelle.
- **Générateurs d'animations procédurales** : Créez des animations *Flash d'impact*, *Image rémanente*, *Inactivité auto*, *Cycle de couleurs* et *Ombre au sol* directement dans l'atlas.
- **Générateur d'arc d'attaque** : Synthétisez des arcs d'armes de mêlée avec amplitude, épaisseur et fondu personnalisables.
- **Décalage avec bouclage** : Décalez les pixels horizontalement/verticalement avec bouclage et aperçu en direct pour créer des tuiles sans raccord.

### 7. Sélection de précision, RotSprite et Scale2x

- **Suite de sélection** : Rectangle de sélection, Lasso polygonal à ligne de balayage, Baguette magique, Dilater / Contracter / Bordure (Cercle, Carré, Losange), Inverser, Supprimer et Copier/Couper/Coller entre images.
- **Transformations respectueuses du pixel** : Rotation à angle libre via **RotSprite** ou Plus proche voisin (<kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>R</kbd>) plus mise à l'échelle **Scale2x** sans flou.
- **Ergonomie de la toile** : Verrouiller l'alpha, retournement horizontal temporaire de la vue (<kbd>Alt</kbd>+<kbd>F</kbd>), règles et repères (<kbd>Ctrl</kbd>+<kbd>R</kbd>) et **symétrie 8 axes / diagonale** avec bouclage en mosaïque `3×3`, Horizontal et Vertical.

### 8. Filtres pixels, effets en direct et menu Stylet expérimental

- **Filtres pixels** : Courbes (RVB + canaux R/V/B), Postériser, Désaturer (Luminance Rec.709) et Détacher avec aperçu en temps réel sur la toile.
- **Effets en direct** : Remplacer la couleur (<kbd>Maj</kbd>+<kbd>R</kbd>) avec pipettes toile/palette, Réglage TSV (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Générateur de contour auto (Extérieur/Intérieur, jointures Cercle/Carré/Losange), Matrices de convolution 3×3 (Flou, Netteté, Détection de bords, Estampage) et Nettoyage des pixels isolés en 1 clic.
- **Menu Stylet (Expérimental)** : Menu supérieur dédié à la dynamique de pression de tablette (Taille / Opacité), curseur + champ numérique de stabilisateur et préréglages de pinceau.

### 9. Gestion des palettes, variantes de personnages et dégradés

- **25+ Palettes intégrées** : DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 et plus encore.
- **Import & Export** : `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) et nuanciers `.png`.
- **Variantes de personnages (Swaps) & Dégradés** : Définissez des variantes nommées (Défaut, Or, Ombre, etc.) avec remappage instantané de tout l'atlas, Adapter à la palette avec tramage et génération automatique de dégradés à 2 points.

### 10. Empaquetage intelligent d'atlas, échange .aseprite et export moteur

- **Empaqueteur d'atlas intelligent** : Rognage des marges vides, dimensions Puissance de Deux (POT), extrusion des bords (élimine le bavure de texture), **ignorer les images vides** et **ne stocker qu'une fois les images identiques** tout en remappant exactement balises et tranches.
- **Import & Export binaire `.aseprite` / `.ase`** : Échange complet des calques, groupes, cellules liées, modes de fusion, durées d'image, balises et tranches (8 bits indexé et RVBA).
- **Exports moteurs et ressources** : **Export vidéo WebM** pur Rust (encodeur VP8 `.webm` avec préréglages de qualité/échelle/FPS), Godot 4 `SpriteFrames` (`.tres`), JSON de feuille de sprites standard, `GIF` animé (gestion de l'effacement d'arrière-plan), `APNG` animé, Windows `.ico` / `.cur` (avec points chauds de pivot), séquence PNG `.zip` et **Export par lot (.zip)** par balise d'animation, calque ou parties 9-slice.
- **Découpeur & 9-Slice interactif** : Détectez automatiquement les limites de sprites et testez vos boîtes UI 9-slice redimensionnables avec export JSON en 1 clic.

### 11. Ergonomie classique, 35 thèmes, 37 langues et récupération après plantage

- **Palette de commandes & Raccourcis personnalisés** : Recherchez n'importe quelle action via la Palette de commandes, réassignez les raccourcis avec protection contre les conflits et consultez tous les raccourcis dans la fenêtre groupée (<kbd>F1</kbd>).
- **Mode Focus & Multi-onglets** : Masquez tous les panneaux avec <kbd>Tab</kbd>, travaillez sur plusieurs projets ouverts en onglets et accédez aux fichiers récents depuis l'écran d'accueil ou `Fichier → Récents`.
- **35 Thèmes & 37 Langues** : Studio Sombre/Clair, Système (synchronisation auto de la chronologie claire), terminaux CRT et thèmes consoles/PC rétro — tous vérifiés WCAG AA — plus traductions UI natives complètes en **37 langues**.
- **Sauvegarde auto & Historique visuel** : Sauvegarde automatique en arrière-plan toutes les 45 secondes avec récupération après plantage, écritures atomiques et Historique visuel Annuler/Rétablir.

### 12. Studio Tilemap et Tileset

- **Conversion bidirectionnelle de calques** : Convertissez n'importe quel calque de pixels en tilemap `8×8`, `16×16`, `24×24` ou `32×32` et reconvertissez-le en pixels (calque actif ou nouveau calque) avec Annuler complet.
- **Modes `Tuiles` et `Pixels` synchronisés en direct** : Placez, effacez et prélevez des tuiles avec les transformations `Miroir H`, `Miroir V` et `Rotation 90°` en `Mode Tuiles`, ou peignez les pixels individuels d'une tuile en `Mode Pixels` pour mettre à jour instantanément chaque instance sur toute la carte.
- **Optimisation et export de tileset** : Dédupliquez les tuiles via **Fusionner les doublons** (avec correspondance optionnelle des symétries retournées/pivotées), nettoyez les tuiles superflues via **Supprimer les inutilisées**, copiez un **JSON Tilemap** compact ou cuisez la **Planche de Tileset** optimisée sur un nouveau calque.

### 13. Serveur MCP de bureau intégré (40 outils IA et vision PNG)

OniAnvil intègre un serveur **Model Context Protocol (MCP)** local (`Aide → Serveur MCP (Agents IA)...`) dans ses versions de bureau, permettant aux agents IA de programmation et de création (Claude, Cursor, Antigravity et tout client MCP) d'inspecter, dessiner, animer, filtrer et exporter des projets de sprites ouverts en toute sécurité.

- **Local d'abord et sécurisé** : Écoute strictement sur `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), désactivé par défaut, prend en charge l'authentification optionnelle par **jeton Bearer**, affiche un journal d'audit en direct **Activité récente des agents**, inclut un bouton **Copier la config JSON MCP** en un clic, exécute un pont en arrière-plan pour fonctionner même lorsque la fenêtre n'est pas active et encapsule chaque outil modificateur dans **Undo/Redo** complet.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Catégorie | Nb | Outils MCP implémentés |
|:---|:---:|:---|
| **Projet, navigation et historique** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Vision et inspection de pixels** | 3 | `render_frame_png` *(image PNG base64)*, `render_spritesheet_png` *(atlas PNG base64)*, `get_frame_pixels` |
| **Primitives de dessin et grille de pixels** | 6 | `set_pixels`, `draw_pixel_grid` *(art ASCII par palette)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Opérations d'images et transformations** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Calques et fusion** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(visibilité, opacité, mode de fusion, verrouillage)*, `move_layer`, `merge_layer_down` |
| **Palettes** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtres, FX procéduraux et interpolation** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Pivot, sockets et export** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Contrôles et raccourcis clavier

> [!NOTE]
> Sur macOS, utilisez **<kbd>Command (⌘)</kbd>** partout où **<kbd>Ctrl</kbd>** est indiqué ci-dessous.

| Raccourci | Outil / Action | Description |
|:---|:---|:---|
| <kbd>B</kbd> | **Crayon** | Dessin précis au pixel près avec mode Pixel-Perfect optionnel |
| <kbd>E</kbd> | **Gomme** | Efface les pixels jusqu'à transparence |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipette** | Prélève une couleur sur la toile ou le croquis de référence |
| <kbd>G</kbd> | **Remplissage / Dégradé** | Bascule entre Remplissage et Dégradé tramé |
| <kbd>L</kbd> | **Ligne** | Trace des lignes droites avec aperçu et alignement Maj |
| <kbd>C</kbd> | **Courbe** | Courbe de Bézier quadratique en 3 clics |
| <kbd>U</kbd> | **Rectangle** | Rectangles et carrés avec contour ou pleins |
| <kbd>O</kbd> | **Ovale / Ellipse** | Ellipses et cercles avec contour ou pleins |
| <kbd>D</kbd> | **Pinceau de tramage** | Peint des motifs matriciels de tramage en damier |
| <kbd>S</kbd> | **Outil d'ombrage** | Éclaircissement / Assombrissement incrémental selon la palette |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Aérographe / Doigt / Dispersion** | Pulvérisation texturée, étalement alpha-sûr et dispersion de tampons |
| <kbd>M</kbd> | **Sélection rectangulaire** | Sélection rectangulaire avec fourmis animées |
| <kbd>Q</kbd> | **Sélection lasso** | Sélection polygonale pleine à main levée |
| <kbd>W</kbd> | **Baguette magique** | Sélectionne les zones contiguës de couleur identique |
| <kbd>P</kbd> | **Point de pivot** | Place l'origine du sprite et les points d'action |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Mode Focus / Retourner la vue** | Masque les panneaux latéraux (<kbd>Tab</kbd>) ou retourne la toile (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Intervertir les couleurs** | Échange les couleurs principale et secondaire |
| <kbd>[</kbd> / <kbd>]</kbd> | **Taille du pinceau** | Diminue / Augmente la taille du pinceau (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Copier** | Copie les pixels sélectionnés dans le presse-papiers |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Couper** | Coupe les pixels sélectionnés dans le presse-papiers |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Coller** | Colle les pixels du presse-papiers dans l'image active |
| <kbd>Suppr</kbd> / <kbd>Retour</kbd> | **Supprimer** | Efface les pixels dans la sélection active |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Tout sélectionner** | Sélectionne tous les pixels de l'image active |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Échap</kbd> | **Désélectionner** | Efface le masque de sélection actif |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Maj</kbd> + <kbd>I</kbd> | **Inverser la sélection** | Inverse le masque de sélection actif |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Maj</kbd> + <kbd>D</kbd> | **Dupliquer l'image** | Duplique l'image active dans la chronologie |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Taille de la toile** | Ouvre la fenêtre de redimensionnement 9-Grille avec ancrage |
| <kbd>Entrée</kbd> / <kbd>Ctrl</kbd>+<kbd>Espace</kbd> | **Lecture / Pause** | Bascule la lecture de l'animation dans la chronologie |
| <kbd>Maj</kbd> + <kbd>R</kbd> | **Remplacer la couleur** | Ouvre le dialogue de remplacement de couleur avec aperçu direct |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Réglage couleur** | Ouvre le dialogue Teinte / Saturation / Contraste TSV |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Maj</kbd> + <kbd>R</kbd> | **Rotation libre** | Ouvre le dialogue de rotation à angle libre (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Annuler** | Annule le dernier trait ou la dernière action |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Maj</kbd>+<kbd>Z</kbd> | **Rétablir** | Rétablit l'action précédemment annulée |
| <kbd>Espace</kbd> + Glisser / Clic molette | **Déplacer la toile** | Déplacement fluide et infini sur la toile |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Molette / <kbd>+</kbd> / <kbd>-</kbd> | **Zoom** | Zoom net centré sur le curseur de la souris |
| <kbd>1</kbd> / <kbd>2</kbd> | **Mode d'affichage** | Bascule entre Vue Image (<kbd>1</kbd>) et Vue Atlas (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Ajuster la toile** | Centre automatiquement l'image active dans l'espace de travail |
| <kbd>F1</kbd> | **Aide** | Ouvre la fenêtre des raccourcis clavier |

---

## Premiers pas

### Binaires autonomes

Téléchargez les binaires précompilés autonomes depuis **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** ou installez via **[itch.io](https://rbm13s.itch.io/onianvil)** :

- **Windows** : Téléchargez `OniAnvil-1.5.0-windows-x86_64.zip`, extrayez et double-cliquez sur `OniAnvil.exe`.
- **Linux** : Téléchargez `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portable) ou installez le paquet Debian/Ubuntu `onianvil_1.5.0_amd64.deb` :
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS** : Téléchargez `OniAnvil-1.5.0-macos-universal.zip`, extrayez et glissez `OniAnvil.app` dans le dossier Applications. Le binaire universel s'exécute nativement sur Apple Silicon (M1/M2/M3/M4) et Intel.
- **Web** : Exécutez directement dans votre navigateur sans rien installer : **[Lancer l'application WebAssembly](https://rbm13s.github.io/OniAnvil/app/?lang=fr)**.
  > [!WARNING]
  > La version WebAssembly (navigateur) a le statut **Expérimental**. En raison des restrictions de bac à sable du navigateur, des différences WebGL/WebGPU et des limites du presse-papiers, de légers problèmes graphiques ou de performance peuvent survenir par rapport à la version bureau native. Pour la production, les versions natives sont fortement recommandées.

---

### Compiler depuis les sources

#### Prérequis
- **Chaîne d'outils Rust** : Installez Rust (1.88+ recommandé) via [rustup.rs](https://rustup.rs/) :
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Dépendances de compilation Linux** (Debian/Ubuntu) :
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Compiler et exécuter la version bureau native
```bash
# Cloner le dépôt
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Lancer la suite de tests
cargo test

# Compiler et exécuter le binaire release optimisé
cargo run --release
```

#### 2. Compiler la version WebAssembly (via Trunk)
```bash
# Installer la cible wasm32 et le constructeur Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Lancer le serveur de développement local avec rechargement à chaud
trunk serve

# Générer les fichiers release optimisés dans docs/app/
./build_wasm.sh        # Sous Linux/macOS
./build_wasm.ps1       # Sous Windows PowerShell
```

---

## Format de fichier et architecture compagnon

OniAnvil évite les formats binaires propriétaires. Chaque projet se compose de deux fichiers propres et faciles à versionner :

```
my_character/
├── my_character.png            # Feuille de sprites PNG standard (ouvrable dans tout moteur)
└── my_character.onianvil.json  # Fichier compagnon de métadonnées
```

Le fichier compagnon `.onianvil.json` stocke :
- La configuration de la grille : dimensions d'image, nombre de colonnes, nombre d'images.
- Les hiérarchies de calques : noms de pistes, niveaux d'opacité, visibilité, états verrouillés.
- Les balises d'animation : nom, indices d'image début/fin, sens de lecture (Avant, Arrière, Ping-Pong), durées d'image.
- Les définitions de palette : nuances actives, variantes de peau nommées, indice de variante actif.
- L'état du croquis de référence : chemin de l'image, échelle, décalage, rotation, opacité, mode de calque.
- Les points de pivot : points d'action personnalisés, ancrages d'armes et centres de collision.

---

## Contribuer et remerciements

Contributions, rapports de bogues et suggestions de fonctionnalités sont les bienvenus !
1. Forkez le dépôt sur GitHub.
2. Créez une branche de fonctionnalité : `git checkout -b feature/my-new-feature`.
3. Validez vos modifications : `git commit -am 'Add new pixel tool'`.
4. Poussez la branche : `git push origin feature/my-new-feature`.
5. Ouvrez une Pull Request.

### Remerciements
- Sprite de démonstration **"Cat 2D Pixel Art"** créé par **xzany** ([page projet itch.io](https://xzany.itch.io/cat-2d-pixel-art)).
- Construit avec la formidable bibliothèque GUI **[egui](https://github.com/emilk/egui)** et l'écosystème graphique **[wgpu](https://wgpu.rs/)**.
- Iconographie fournie par **[Font Awesome Free](https://fontawesome.com)** de @fontawesome (Icônes : CC BY 4.0, Polices : SIL OFL 1.1, Code : Licence MIT).
- Palettes rétro sélectionnées incluant **DB8**, **DB16** et **DB32** créées par **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), ainsi que la palette classique **Windows 95 (256)**.

---

## Licence et avertissement

Ce projet est distribué sous la **[Licence MIT](../LICENSE)**. Vous êtes libre d'utiliser, modifier, distribuer et intégrer OniAnvil dans des pipelines de développement de jeux commerciaux ou personnels.

### Exclusion de garantie et limitation de responsabilité
> [!IMPORTANT]
> **OniAnvil** est distribué **gratuitement** **« TEL QUEL »** et **« SELON DISPONIBILITÉ »**, sans garantie ni condition d'aucune sorte, expresse ou implicite.
> 
> En aucun cas l'auteur ou les auteurs, les titulaires de droits d'auteur ou les contributeurs ne pourront être tenus responsables de tout dommage direct, indirect, accessoire, spécial, exemplaire ou consécutif (y compris, mais sans s'y limiter, la perte de données, la corruption de fichiers, une panne matérielle, une perte de profits ou une interruption d'activité) résultant de l'utilisation ou de l'impossibilité d'utiliser ce logiciel. Vous assumez l'entière responsabilité et tous les risques liés à l'utilisation de ce programme.
