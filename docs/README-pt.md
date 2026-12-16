<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Estúdio de pixel art e animação papel vegetal (Onion-Skin) construído em torno de atlas prontos para jogos**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-ergonomia-clássica-35-temas-37-idiomas-e-recuperação-de-falhas)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#primeiros-passos)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=pt)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Experimentar o OniAnvil no navegador (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=pt)** *(⚠️ Compilação experimental: pode conter limitações e erros de WebGL/WASM)* • **[🌐 Site oficial da documentação](https://rbm13s.github.io/OniAnvil/pt.html)**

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
**Português** •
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

## Índice

- [Introdução](#introdução)
- [Pilares principais](#pilares-principais)
- [Capturas de ecrã e tour visual](#capturas-de-ecrã-e-tour-visual)
- [Referência completa de ferramentas (18 ferramentas)](#referência-completa-de-ferramentas-18-ferramentas)
- [Documentação funcional](#documentação-funcional)
  - [1. Arquitetura centrada no atlas e armazenamento aberto](#1-arquitetura-centrada-no-atlas-e-armazenamento-aberto)
  - [2. Grupos de camadas, 16 modos de mesclagem, máscaras de recorte e linha do tempo](#2-grupos-de-camadas-16-modos-de-mesclagem-máscaras-de-recorte-e-linha-do-tempo)
  - [3. Pré-visualização ao vivo em tempo real e modo de tela cheia](#3-pré-visualização-ao-vivo-em-tempo-real-e-modo-de-tela-cheia)
  - [4. Papel vegetal (Onion Skinning) e interpolação de quadros](#4-papel-vegetal-onion-skinning-e-interpolação-de-quadros)
  - [5. Camada de referência e conversão de esboço em sprite](#5-camada-de-referência-e-conversão-de-esboço-em-sprite)
  - [6. Geradores procedurais de VFX e animação](#6-geradores-procedurais-de-vfx-e-animação)
  - [7. Seleção de precisão, RotSprite e Scale2x](#7-seleção-de-precisão-rotsprite-e-scale2x)
  - [8. Filtros de pixel, efeitos ao vivo e menu Caneta experimental](#8-filtros-de-pixel-efeitos-ao-vivo-e-menu-caneta-experimental)
  - [9. Gestão de paletas, variações de personagem e rampas de cor](#9-gestão-de-paletas-variações-de-personagem-e-rampas-de-cor)
  - [10. Empacotamento inteligente de atlas, ida e volta .aseprite e exportação](#10-empacotamento-inteligente-de-atlas-ida-e-volta-aseprite-e-exportação)
  - [11. Ergonomia clássica, 35 temas, 37 idiomas e recuperação de falhas](#11-ergonomia-clássica-35-temas-37-idiomas-e-recuperação-de-falhas)
  - [12. Estúdio de Tilemap e Tileset](#12-estúdio-de-tilemap-e-tileset)
  - [13. Servidor MCP Desktop integrado (40 ferramentas de agentes de IA e visão PNG)](#13-servidor-mcp-desktop-integrado-40-ferramentas-de-agentes-de-ia-e-visão-png)
- [Controles e atalhos de teclado](#controles-e-atalhos-de-teclado)
- [Primeiros passos](#primeiros-passos)
  - [Binários autónomos](#binários-autónomos)
  - [Compilar a partir do código-fonte](#compilar-a-partir-do-código-fonte)
- [Formato de ficheiro e arquitetura complementar](#formato-de-ficheiro-e-arquitetura-complementar)
- [Contribuições e agradecimentos](#contribuições-e-agradecimentos)
- [Licença e aviso legal](#licença-e-aviso-legal)

---

## Introdução

**OniAnvil** (*de **Oni**on-Skinning + **Anvil** Sprite Forge*) é um estúdio rápido e de código aberto para pixel art e animação de sprites escrito em Rust. Executa nativamente com aceleração por hardware (`wgpu`) no Windows, Linux e macOS Universal, bem como sem instalação em navegadores modernos via WebAssembly (`glow`).

A maioria dos editores de sprites trata a animação como camadas isoladas que precisam ser achatadas, fatiadas e reempacotadas antes de chegarem a um motor de jogo. **O OniAnvil trabalha com foco no atlas:** a textura da folha de sprites (`atlas_rgba`) é a fonte principal de verdade. Quadros, grupos de camadas, modos de mesclagem, etiquetas de animação, margens 9-slice e pontos de ação permanecem sempre sincronizados com o atlas.

## Pilares principais

- **Interface clássica e sem distrações**: Organização de trabalho familiar (18 ferramentas com ícones à esquerda, tela no centro, pré-visualização ao vivo e paleta à direita, linha do tempo multipista em baixo), modo foco com <kbd>Tab</kbd>, **Paleta de comandos** pesquisável e personalização completa de atalhos com deteção de conflitos.
- **Rápido, leve e multiplataforma**: Arranque instantâneo nativo em Rust, renderização incremental Pixel Perfeito, **Windows / Linux (`.tar.gz` e `.deb`) / macOS Universal / Navegador (WASM)**, **37 idiomas nativos** e **35 temas verificados segundo WCAG AA**.
- **Papel vegetal e interpolação de quadros**: Fantasmas de múltiplos quadros (coloração anterior/seguinte, curva de opacidade, repetição em ciclo) combinados com **4 modos de interpolação** (*Fluxo de pixels*, *Movimento coerente*, *Morfose de pontilhado*, *Dissolução cruzada*).
- **Camada de referência e rasterizador de esboços**: Contorne referências PNG/JPEG/WebP (`Pixels 1:1`, escala, rotação, opacidade) ou converta arte conceitual e imagens de IA diretamente em sprites nítidos com **7 modos de amostragem**, **10 algoritmos de pontilhado** e remoção de fundo por Chroma Key.
- **Geradores procedurais de VFX, iluminação 2.5D e física**: **Gerador de Fogo / VFX** em ciclo contínuo (com rastreamento de ponto de ação), **Física de Tecido FX**, **Motor de Luz e Textura 2.5D** (mapas pintáveis de profundidade/brilho/inclinação e até 4 luzes coloridas ajustadas à paleta), **Partículas Físicas com Colisão em Sprites**, **Texto Pixel Estilizado**, **Arco de corte**, *Clarão de impacto*, *Imagem residual*, *Animação ociosa automática*, *Ciclo de cores*, *Sombra no chão* e **Deslocar tela com quebra** com pré-visualização ao vivo.
- **Estúdio de Tilemap e Tileset**: Converta camadas de pixels em tilemaps e vice-versa, alterne entre os modos `Tiles` / `Pixels` (editar pixels de um tile atualiza todas as instâncias ao vivo), inverta/rode pincéis de tiles (`H`/`V`/`90°`), desduplique tiles (`Mesclar duplicados` com correspondência de simetria, `Remover não usados`) e exporte folhas de tileset ou JSON.
- **Pilha de camadas profissional, ida e volta `.aseprite` e exportação WebM**: **Grupos de camadas** aninhados, **16 modos de mesclagem**, **máscaras de recorte**, **opacidade por célula**, **importação e exportação** binária de `.aseprite` / `.ase`, **exportação de vídeo WebM** em Rust puro, desduplicação inteligente de atlas, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` e exportação em lote `.zip`.
- **Servidor MCP Desktop integrado (40 ferramentas de IA)**: Servidor local Model Context Protocol em `127.0.0.1:7842/mcp` com **40 ferramentas**, **visão PNG**, ponte em segundo plano, autenticação opcional por token Bearer e Desfazer/Refazer completo para que agentes de IA (Claude, Cursor, Antigravity) possam inspecionar, desenhar, animar e exportar sprites em segurança.
- **Segurança integrada**: **Salvamento automático em segundo plano a cada 45 segundos** sem bloqueios com recuperação de falhas, gravações atómicas `.png` + `.onianvil.json`, separadores para múltiplos documentos e **Histórico visual** de Desfazer/Refazer.

---

## Capturas de ecrã e tour visual

> 🎬 **Assista às demonstrações em vídeo online:** Os reprodutores HTML5 interativos para todas as 8 demonstrações de fluxo de trabalho, ferramentas e geradores estão disponíveis em **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (ou diretamente em [`docs/video/`](video)):
> [Fluxo de trabalho e papel vegetal](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Converter esboço em sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Quadros intermediários](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Fogo / VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Arco de corte](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Animações procedurais](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Grade 3×3 e simetria](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Curva Bézier](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Tela principal e área de trabalho
*Espaço de trabalho pixel art de alto desempenho com janela de visualização acelerada por hardware, linha do tempo multipista, pré-visualização ao vivo, amostras de paleta e barras de ferramentas de precisão.*

<p align="center">
  <img src="screenshots/main.png" alt="Espaço de trabalho principal OniAnvil Escuro" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="Espaço de trabalho principal OniAnvil Claro" width="950" />
</p>

<br/><br/>

### 2. Linha do tempo de animação multipista
*Linha do tempo multipista não linear com faixas de camadas empilhadas (`V1, V2...`), instâncias de células ligadas (`🔗`), multiplicadores de retenção e etiquetas de animação coloridas.*

<p align="center">
  <img src="screenshots/timeline.png" alt="Linha do tempo multipista OniAnvil" width="950" />
</p>

<br/><br/>

### 3. Ferramentas de precisão e barra de ações
*Conjunto completo de 18 ferramentas de desenho com painéis de 1 e 2 colunas orientados a ícones (`34×28` botões com dicas), combinado com uma barra contextual limpa para tamanho do pincel, pixel perfeito, bloquear alfa, simetria (Horiz., Vert., Quádrupla, Diagonal, 8×) e modos de visualização.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="Barra de ações OniAnvil" /><br/><br/>
  <img src="screenshots/tools.png" alt="Ferramentas OniAnvil em 2 colunas" />
</p>

<br/><br/>

### 4. Animação ao vivo em tempo real e prévia em tela cheia
*Painel dedicado de reprodução ao vivo com filtragem por etiquetas, modos Reverso/Vai-e-vem, FPS variável, controlos de zoom/deslocamento e janela de prévia em tela cheia (`Ajustar` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="Pré-visualização ao vivo OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="Zoom na pré-visualização ao vivo" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Prévia em tela cheia" />
</p>

<br/><br/>

### 5. Gestão de paletas, variações e rampas de cor
*Motor de cores completo com caixas de cor Principal/Secundária, geração automática de rampas de cor entre dois pontos e variações de paleta nomeadas.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="Paleta e variações OniAnvil" />
</p>

<br/><br/>

### 6. Contorno de esboço de referência e conversão avançada "Converter esboço em sprite"
*Carregue esboços ou fotografias como camada inferior/superior com controlos de transformação, amostragem inteligente com ajuste à paleta e fantasmas de papel vegetal multi-quadro.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="Esboço e papel vegetal OniAnvil" />
</p>

<br/>

#### Converter esboço em sprite (Rasterizador de arte conceitual e IA)
*Converta esboços de referência e arte de IA diretamente em sprites nítidos com 7 algoritmos de amostragem (Dominante, Mediana, Prioridade de contraste, Croma máximo, Gaussiano, Média de área, Ponto central), 10 modos de pontilhado (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Ruído azul, Linhas de varredura) com proteção de contornos e remoção de fundo por Chroma Key (amostragem no sprite pixelizado ou no esboço original).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Janela Converter esboço em sprite" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Pré-visualização ao vivo do esboço" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Modos de amostragem" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 modos de pontilhado" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Remoção de fundo e ajuste de cor" />
</p>

<br/><br/>

### 7. Pontos de pivô e pontos de ação de colisão
*Defina o centro de origem do sprite e pontos de ação nomeados para o jogo (âncoras de arma, emissores de projéteis, cabeça, passos) com manipuladores interativos na tela.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="Pontos de pivô e ação OniAnvil" />
</p>

<br/><br/>

### 8. Fatiador de folha de sprites, escalador 9-Grid e prévia interativa 9-Slice
*Fatiamento automático por autocorrelação de limites, configuração de margens 9-slice para interface e pré-visualização interativa de redimensionamento 9-Slice com cópia JSON num clique.*
<p align="center">
  <img src="screenshots/slicer.png" alt="Fatiador de folha OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="Dimensionador 9-Slice OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Prévia interativa 9-Slice" />
</p>

<br/><br/>

### 9. Efeitos de imagem em tempo real e filtros de pixel (com prévia ao vivo)
*Todos os diálogos de efeito incluem pré-visualização ao vivo na tela, conta-gotas interativos, filtros de pixel Curvas/Posterizar/Dessaturar/Remover manchas e cancelamento não destrutivo.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Filtros de pixel" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Gerador de contorno" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Substituir cor" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Matiz, saturação e contraste" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Filtro matricial" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Remapear para paleta" />
</p>

<br/><br/>

### 10. Geradores procedurais de VFX e animação
*Gere fogo/fumo/plasma em ciclo contínuo com rastreamento de ponto de ação, Clarão de impacto / Imagem residual / Animação ociosa automática / Ciclo de cores / Sombra no chão, Arcos de corte e Deslocar tela com quebra.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Gerador de Fogo / VFX" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Geradores de animação procedural" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Gerador de arco de corte" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Deslocar tela com quebra" />
</p>

<br/><br/>

### 11. Grelha da tela e modos de fundo
*Alterne facilmente entre grelhas de pixels, grelhas de tiles, xadrez escuro, xadrez claro e cores de fundo sólidas personalizadas.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Grelha e xadrez escuro" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Xadrez claro" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Fundo sólido personalizado" />
</p>

<br/><br/>

### 12. Assistente de novo projeto
*Configure as dimensões da tela, quadros, disposição em colunas e escolha entre mais de 20 paletas retro autênticas ao iniciar um projeto.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Assistente de novo projeto" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Paletas de novo projeto" />
</p>

<br/><br/>

### 13. 35 temas retro e modernos autênticos
*Inclui amostras visuais estilo DaisyUI, lista compacta deslizável, Studio Dark, Studio Light, fósforos CRT Âmbar/Verde/Ciano, consolas retro (PlayStation 1, Game Boy, SNES, Dreamcast, Mega Drive) e temas de estúdio.*
<p align="center">
  <img src="screenshots/themes.png" alt="Menu de temas" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="Tema CRT Âmbar" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="Tema PSX" />
</p>

<br/><br/>

### 14. Sistema de menus, Paleta de comandos e atalhos configuráveis
*Menus superiores compactos alinhados por ícones (`Arquivo`, `Editar`, `Selecionar`, `Filtros`, `Caneta`, `Gerar`, `Exibir`, `Idioma`, `Ajuda`), Paleta de comandos pesquisável, personalização completa de atalhos com proteção contra conflitos e folha de atalhos agrupada num único ecrã.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Menu Arquivo" />
  <img src="screenshots/edit_menu.png" alt="Menu Editar" />
  <img src="screenshots/select_menu.png" alt="Menu Selecionar" />
  <img src="screenshots/filters_menu.png" alt="Menu Filtros" />
  <img src="screenshots/pen_menu.png" alt="Menu Caneta (Experimental)" />
  <img src="screenshots/generate_menu.png" alt="Menu Gerar" />
  <img src="screenshots/view_menu.png" alt="Menu Exibir" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Paleta de comandos" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Configurar atalhos" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Janela de ajuda e atalhos" />
</p>

<br/><br/>

### 15. Redimensionamento de tela 9-Grid (fixação de âncora) e interpolação de quadros
*Grelha interativa de 9 pontos de ancoragem (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) para expandir ou cortar a tela fixando o conteúdo em qualquer quadrante ou no centro, além da síntese de quadros intermediários com 4 algoritmos de movimento.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="Redimensionamento 9-Grid" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Gerador de quadros intermediários" />
</p>

</div>

---

## Referência completa de ferramentas (18 ferramentas)

O OniAnvil inclui 18 ferramentas de precisão para desenho, pincel, formas, seleção e metadados. Os ícones são renderizados com o pacote de código aberto **Font Awesome Free** *(Ícones: CC BY 4.0, Fontes: SIL OFL 1.1)*.

| Ferramenta | Ícone | Atalho | Tamanho do pincel | Pixel Perfeito | Descrição |
|:---|:---:|:---:|:---:|:---:|:---|
| **Lápis** | ✏️ | <kbd>B</kbd> | 1..32 px | Sim | Ferramenta principal de desenho com limpeza incremental de cantos **Pixel Perfeito**, carimbos personalizados da seleção (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) e rotação de carimbo. |
| **Borracha** | 🧹 | <kbd>E</kbd> | 1..32 px | Sim | Apaga pixels para transparência (`[0, 0, 0, 0]`), suporta Pixel Perfeito em 1px e substituição de cor com o botão direito. |
| **Conta-gotas** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Não | Botão esquerdo recolhe a cor Principal; botão direito recolhe a cor Secundária da tela, camadas ou esboço de referência. |
| **Balde de tinta** | 🪣 | <kbd>G</kbd> | N/D | Não | Preenchimento BFS por fila com Tolerância de cor configurável (`0..=255`) e limites de seleção. |
| **Gradiente** | 🌈 | <kbd>G</kbd> *(alternar)* | N/D | Não | Gradientes Lineares, Radiais e Angulares entre as cores Principal e Secundária com predefinições e opções Bayer/pontilhado. |
| **Linha** | 📏 | <kbd>L</kbd> | 1..16 px | Não | Ferramenta de linha de Bresenham com prévia ao arrastar e bloqueio de ângulos 45°/90° com <kbd>Shift</kbd>. |
| **Curva** | 〰️ | <kbd>C</kbd> | 1..16 px | Sim | Curva Bézier quadrática em 3 cliques (suporta Pixel Perfeito em 1px). |
| **Retângulo** | ⬜ | <kbd>U</kbd> | 1..16 px | Não | Retângulos com contorno ou preenchidos. Mantenha <kbd>Shift</kbd> para quadrado 1:1. |
| **Elipse** | ⭕ | <kbd>O</kbd> | 1..16 px | Não | Elipses e círculos por ponto médio. Mantenha <kbd>Shift</kbd> para círculo perfeito. |
| **Pincel de pontilhado** | 🏁 | <kbd>D</kbd> | 1..32 px | Não | Pinta padrões alternados de pontilhado em xadrez entre as cores de Primeiro e Segundo plano. |
| **Ferramenta de sombreamento** | 🌓 | <kbd>S</kbd> | 1..32 px | Não | Sombreamento incremental de Clarear (Dodge) e Escurecer (Burn) ao longo das rampas da paleta ativa. |
| **Aerógrafo** | 💨 | <kbd>Y</kbd> | 1..32 px | Não | Pulverização aleatória de pixels com densidade/raio ajustáveis e suporte a quebra em mosaico. |
| **Borrar** | 👆 | <kbd>K</kbd> | 1..32 px | Não | Mistura suave de pixels com alfa pré-multiplicado sem auréolas escuras nas bordas. |
| **Dispersão** | ✨ | <kbd>J</kbd> | 1..32 px | Não | Dispersa traços de pincel ou carimbos personalizados capturados com variação de posição e rotação. |
| **Seleção retangular** | ⬚ | <kbd>M</kbd> | N/D | Não | Seleção retangular com formigas em marcha animadas, modificadores Adicionar/Subtrair/Intersetar e mover ao arrastar. |
| **Seleção de laço** | ➰ | <kbd>Q</kbd> | N/D | Não | Laço poligonal à mão livre com preenchimento por varredura recortado ao quadro em laços que se cruzam. |
| **Varinha mágica** | 🪄 | <kbd>W</kbd> | N/D | Não | Seleção de cor contígua ou global com tolerância RGB ajustável. |
| **Ponto de pivô** | 🎯 | <kbd>P</kbd> | N/D | Não | Colocação interativa da origem do sprite (`0..=fw`, `0..=fh`) e pontos de ação nomeados (`weapon`, `head`, `emitter`, etc.). |

---

## Documentação funcional

### 1. Arquitetura centrada no atlas e armazenamento aberto

No OniAnvil, o atlas de textura principal (`atlas_rgba`) representa a folha de sprites real carregada pelo seu motor de jogo:
- **Modo Quadro (`1`)**: Foca num único quadro de animação ativo enquanto atualiza imediatamente a sua célula no atlas.
- **Modo Atlas (`2`)**: Exibe toda a grelha da folha de sprites para verificações de alinhamento macro e edições em lote.
- **Armazenamento duplo complementar**: Os projetos são salvos como um `.png` padrão sem perdas acompanhado de um ficheiro auxiliar `.onianvil.json` com grupos de camadas, modos de mesclagem, etiquetas, multiplicadores de retenção, pivôs, margens 9-slice e variações de paleta.
- **Redimensionamento 9-Grid, Re-Grid e Corte automático**: Expanda ou corte a tela ancorada em qualquer um dos 9 quadrantes (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), refatie as dimensões da grelha ou corte automaticamente bordas vazias a partir de `Editar`.

### 2. Grupos de camadas, 16 modos de mesclagem, máscaras de recorte e linha do tempo

A linha do tempo inferior combina faixas de quadros estilo NLE com controlos profissionais de composição:
- **Grupos de camadas e hierarquia**: Organize camadas em pastas recolhíveis com controlos de avanço/recuo.
- **16 modos de mesclagem, máscaras de recorte e opacidade por célula**: Componha com Normal, Multiplicar, Divisão, Sobrepor, Escurecer, Clarear, Subexposição, Superexposição, Luz direta, Luz indireta, Diferença, Exclusão, Matiz, Saturação, Cor e Luminosidade; recorte camadas pela camada inferior; e ajuste a Opacidade da célula por quadro sem duplicar faixas.
- **Controlos de faixa e quadro**: Visibilidade, bloqueio de edição, mesclar para baixo, multiplicadores de retenção (`2×`, `3×`), células ligadas (`🔗`), etiquetas de animação coloridas (`idle`, `walk`, `attack`) e reprodução Avançar / Reverter / Vai-e-vem (`1..=120` FPS).

### 3. Pré-visualização ao vivo em tempo real e modo de tela cheia

- **Painel de prévia ao vivo**: Reproduz animações independentemente do zoom/deslocamento da tela, com filtragem por etiquetas, velocidades variáveis, controlos de Zoom/Deslocamento e fundos sincronizados (Xadrez escuro/claro, Cor sólida personalizada ou Magenta `#FF00FF`).
- **Prévia de sprite em tela cheia**: Janela modal dedicada sem distrações para inspecionar silhueta e ritmo da animação em tela cheia com ajuste `Ajustar` / zoom.

### 4. Papel vegetal (Onion Skinning) e interpolação de quadros

- **Papel vegetal avançado**: Coloração independente para quadros anteriores/seguintes, curvas de queda de opacidade configuráveis, ciclo contínuo entre o primeiro e o último quadro e espiada rápida com <kbd>Espaço</kbd>.
- **Interpolação de quadros (Experimental)**: Sintetize quadros intermediários entre duas poses-chave usando **4 algoritmos de movimento**:
  - **Fluxo de pixels** (trajetórias de deslocamento vetorial),
  - **Movimento coerente** (rastreamento rígido de grupos preservando silhuetas sólidas),
  - **Morfose de pontilhado** (transição ordenada Bayer),
  - **Dissolução cruzada** (mistura alfa suave),
  com modos de direção Bidirecional / Avançar / Reverter, escopo na camada ativa ou em todas as camadas e pré-visualização interativa.

### 5. Camada de referência e conversão de esboço em sprite

- **Camada de referência**: Carregue referências PNG, JPEG ou WebP como Camada inferior ou superior com zoom, deslocamento, rotação, opacidade, alternância `Pixels 1:1` e conta-gotas ajustado à paleta.
- **Converter esboço em sprite**: Transforme arte conceitual ou imagens de IA em sprites nítidos usando **7 modos de amostragem** (*Dominante*, *Mediana*, *Prioridade de contraste*, *Croma máximo*, *Gaussiano*, *Média de área*, *Ponto central*), **10 algoritmos de pontilhado** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Ruído azul*, *Linhas de varredura*) com proteção de contornos, remoção de fundo Chroma Key (preenchimento contínuo ou global na fonte original ou pixelizada) e ajuste de Contraste/Saturação.

### 6. Geradores procedurais de VFX e animação

- **Gerador de Fogo / VFX**: Fogo, fumo e plasma em ciclo contínuo com predefinições, pontilhado, controlos de vento/turbulência, rastreamento de `Ponto de ação` emissor e gravação num clique para uma nova camada.
- **Física de Tecido FX**: Anime capas, bandeiras, estandartes, cabelos e saias com 5 predefinições, colocação interativa de pinos diretamente na pré-visualização, física de vento/ondas/rajadas, sombreamento dinâmico de dobras, ajuste à paleta e gravação em ciclo contínuo de `4/6/8/12/16` quadros.
- **Motor de Luz e Textura 2.5D**: Mapas de profundidade/relevo/inclinação com chanfro automático e pintáveis (`Elevado`, `Plano`, `Profundo`, `Brilho`, `Inclinação`), até **4 luzes coloridas arrastáveis** quantizadas estritamente à paleta ativa, 5 texturas procedurais de microrrelevo (`Pedra`, `Metal`, `Madeira`, `Tijolo`, `Escamas`) e gravação contínua de ciclos de luz animados `Estático / Órbita / Varredura / Pulso`.
- **Gerador de Partículas Físicas com Colisão em Sprites**: 6 predefinições (`Faíscas`, `Chuva`, `Neve`, `Poeira`, `Slime`, `Brasas`), 4 emissores (`Ponto`, `Linha`, `Círculo`, `Borda do sprite`), colisão de pixels com subpassos e ressalto pela normal da superfície contra silhuetas opacas de sprites e chão, gradientes de vida de 3 cores, ajuste à paleta e gravação em ciclo contínuo.
- **Texto Pixel Estilizado**: 3 fontes bitmap pixel-perfect integradas em Rust puro (`Clássica 5×7` com alfabeto latino e cirílico completo, `Compacta 3×5`, `Negrito 7×7`), 5 predefinições de estilo (`Ouro Arcade`, `Diálogo RPG`, `Néon Cyber`, `Pop de Dano`, `Pedra Esculpida`), gradientes com pontilhado Bayer 2×2, contornos, sombras projetadas e animação de onda opcional.
- **Geradores de animação procedural**: Crie animações de *Clarão de impacto*, *Imagem residual*, *Animação ociosa automática*, *Ciclo de cores* e *Sombra no chão* diretamente no atlas.
- **Gerador de arco de corte**: Sintetize rastros de armas corpo a corpo com varredura, espessura e desvanecimento personalizáveis.
- **Deslocar tela com quebra**: Desloque os pixels da tela horizontal e verticalmente com quebra contínua e prévia ao vivo para criar tiles perfeitos.

### 7. Seleção de precisão, RotSprite e Scale2x

- **Conjunto de seleção**: Seleção retangular, Laço poligonal por varredura não zero, Varinha mágica, Expandir / Contrair / Borda (Círculo, Quadrado, Diamante), Inverter, Apagar e Copiar/Cortar/Colar entre quadros.
- **Transformações seguras para pixels**: Rotação em ângulo arbitrário via **RotSprite** ou Vizinho mais próximo (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) além de ampliação **Scale2x** sem desfoque.
- **Ergonomia da tela**: Bloquear alfa, espelhamento horizontal temporário da vista (<kbd>Alt</kbd>+<kbd>F</kbd>), réguas e guias (<kbd>Ctrl</kbd>+<kbd>R</kbd>) e **simetria 8× / diagonal**, além de pintura contínua `3×3`, Horizontal e Vertical.

### 8. Filtros de pixel, efeitos ao vivo e menu Caneta experimental

- **Filtros de pixel**: Curvas (RGB + canais R/G/B), Posterizar, Dessaturar (Luminância Rec.709) e Remover manchas com pré-visualização em tempo real na tela.
- **Efeitos ao vivo**: Substituir cor (<kbd>Shift</kbd>+<kbd>R</kbd>) com conta-gotas na tela/paleta, Ajuste de cor HSV (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Gerador automático de contorno (Externo/Interno, uniões Círculo/Quadrado/Diamante), Kernels de convolução 3×3 (Desfoque, Nitidez, Deteção de bordas, Relevo) e Limpeza de pixels isolados num clique.
- **Menu Caneta (Experimental)**: Menu superior separado de forma limpa para dinâmica de pressão da mesa digitalizadora (Tamanho / Opacidade), estabilizador de pincel e predefinições.

### 9. Gestão de paletas, variações de personagem e rampas de cor

- **Mais de 25 paletas integradas**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 e outras.
- **Importação e exportação**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) e amostras `.png`.
- **Variações de personagem e rampas**: Defina aparências nomeadas (Padrão, Ouro, Sombra, etc.) com remapeamento instantâneo em todo o atlas, Remapear para paleta com pontilhado e geração automática de Rampas de cor de 2 pontos.

### 10. Empacotamento inteligente de atlas, ida e volta .aseprite e exportação

- **Empacotador inteligente de atlas**: Corte margens vazias, dimensionamento Potência de Dois (POT), extrusão de bordas (eliminando sangramento de textura), **ignorar quadros vazios** e **armazenar quadros idênticos uma única vez** remapeando etiquetas e fatias com precisão.
- **Importação e exportação binária `.aseprite` / `.ase`**: Ida e volta completa de camadas, grupos, células ligadas, modos de mesclagem, durações de quadros, etiquetas e fatias (8 bits indexado e RGBA).
- **Exportação para motores e recursos**: **Exportação de vídeo WebM** em Rust puro (codificador `.webm` VP8 com predefinições de qualidade/escala/FPS), Godot 4 `SpriteFrames` (`.tres`), JSON padrão de folha de sprites, `GIF` animado (descarte de fundo), `APNG` animado, `.ico` / `.cur` do Windows (com pontos de pivô), sequência PNG `.zip` e **Exportação em lote (.zip)** por etiqueta de animação, camada ou partes 9-slice.
- **Fatiador de folha e 9-Slice interativo**: Detete automaticamente limites de sprites em folhas brutas e teste caixas de UI escaláveis 9-slice com exportação JSON num clique.

### 11. Ergonomia clássica, 35 temas, 37 idiomas e recuperação de falhas

- **Paleta de comandos e atalhos personalizados**: Pesquise qualquer ação na Paleta de comandos, redefina atalhos com proteção contra conflitos e consulte todas as associações na janela agrupada de Atalhos (<kbd>F1</kbd>).
- **Modo foco e múltiplos separadores**: Oculte todos os painéis com <kbd>Tab</kbd>, trabalhe em vários projetos abertos em separadores e aceda a ficheiros recentes no ecrã inicial ou em `Arquivo → Abrir recente`.
- **35 temas e 37 idiomas**: Studio Dark/Light, Sistema (sincronizando automaticamente a linha do tempo clara), terminais CRT e temas de consolas/PCs retro — todos verificados segundo WCAG AA — além de traduções nativas completas em **37 idiomas**.
- **Salvamento automático e histórico visual**: Salvamento automático em segundo plano a cada 45 segundos sem bloqueios com recuperação de falhas, gravações atómicas e Histórico visual de Desfazer/Refazer.

### 12. Estúdio de Tilemap e Tileset

- **Conversão bidirecional de camadas**: Converta qualquer camada de pixels num tilemap de `8×8`, `16×16`, `24×24` ou `32×32` e grave de volta para pixels (na camada ativa ou numa nova camada) com Desfazer completo.
- **Modos `Tiles` e `Pixels` sincronizados ao vivo**: Coloque, apague e selecione tiles com transformações `Inverter H`, `Inverter V` e `Rodar 90°` no `Modo Tiles`, ou pinte pixels individuais de um tile no `Modo Pixels` para atualizar instantaneamente todas as instâncias no mapa inteiro.
- **Otimização e exportação de Tileset**: Desduplique tiles através de **Mesclar duplicados** (com correspondência opcional de simetrias invertidas/rodadas), remova tiles não utilizados com **Remover não usados**, copie o **JSON de Tilemap** compacto ou grave a **Folha de Tileset** otimizada numa nova camada.

### 13. Servidor MCP Desktop integrado (40 ferramentas de agentes de IA e visão PNG)

O OniAnvil inclui um servidor local integrado **Model Context Protocol (MCP)** (`Ajuda → Servidor MCP (Agentes de IA)...`) nas compilações de computador, permitindo que agentes de IA de programação e arte (Claude, Cursor, Antigravity e qualquer cliente MCP) inspecionem, desenhem, animem, apliquem filtros e exportem projetos de sprites abertos em total segurança.

- **Local e seguro**: Liga-se estritamente a `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), desativado por predefinição, suporta autenticação opcional por **token Bearer**, exibe um registo ao vivo de **Atividade recente de agentes**, inclui um botão de 1 clique **Copiar JSON de configuração MCP**, executa uma ponte em segundo plano para que os agentes funcionem mesmo com a janela sem foco e envolve cada ferramenta de edição em **Undo/Redo** completo.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Categoria | Qtd. | Ferramentas MCP implementadas |
|:---|:---:|:---|
| **Projeto, navegação e histórico** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Visão e inspeção de pixels** | 3 | `render_frame_png` *(conteúdo de imagem PNG em base64)*, `render_spritesheet_png` *(atlas PNG em base64)*, `get_frame_pixels` |
| **Primitivas de desenho e grelha de pixels** | 6 | `set_pixels`, `draw_pixel_grid` *(arte de paleta ASCII)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Operações de quadros e transformações** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Camadas e mesclagem** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(visibilidade, opacidade, modo de mesclagem, bloqueio)*, `move_layer`, `merge_layer_down` |
| **Paletas** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtros, FX procedurais e interpolação** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Pivô, pontos de ação e exportação** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Controles e atalhos de teclado

> [!NOTE]
> No macOS, use **<kbd>Command (⌘)</kbd>** em todo o lado onde **<kbd>Ctrl</kbd>** é indicado abaixo.

| Atalho | Ferramenta / Ação | Descrição |
|:---|:---|:---|
| <kbd>B</kbd> | **Lápis** | Desenho de precisão 1px com modo Pixel Perfeito opcional |
| <kbd>E</kbd> | **Borracha** | Apagar pixels para transparência |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Conta-gotas** | Recolher cor dos pixels da tela ou do esboço de referência |
| <kbd>G</kbd> | **Balde de tinta / Gradiente** | Alternar entre Balde de tinta e Gradiente com pontilhado |
| <kbd>L</kbd> | **Linha** | Desenhar linhas retas com prévia ao vivo e ajuste Shift |
| <kbd>C</kbd> | **Curva** | Ferramenta de curva Bézier quadrática em 3 cliques |
| <kbd>U</kbd> | **Retângulo** | Contorno ou preenchimento geométrico de retângulos e quadrados |
| <kbd>O</kbd> | **Elipse** | Contorno ou preenchimento geométrico de elipses e círculos |
| <kbd>D</kbd> | **Pincel de pontilhado** | Pintar padrões de matriz de pontilhado em xadrez |
| <kbd>S</kbd> | **Ferramenta de sombreamento** | Sombreamento incremental Clarear / Escurecer ao longo da rampa |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Aerógrafo / Borrar / Dispersão** | Pulverização de textura, mistura pré-multiplicada e dispersão de carimbos |
| <kbd>M</kbd> | **Seleção retangular** | Seleção de área retangular com formigas em marcha |
| <kbd>Q</kbd> | **Seleção de laço** | Seleção poligonal à mão livre |
| <kbd>W</kbd> | **Varinha mágica** | Selecionar regiões de cor contígua |
| <kbd>P</kbd> | **Ponto de pivô** | Posicionar a origem do sprite e pontos de ação |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Modo foco / Inverter vista** | Ocultar painéis laterais (<kbd>Tab</kbd>) ou espelhar a vista da tela (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Trocar cores** | Trocar as cores Principal e Secundária |
| <kbd>[</kbd> / <kbd>]</kbd> | **Tamanho do pincel** | Diminuir / Aumentar tamanho do pincel (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Copiar** | Copiar pixels selecionados para a área de transferência |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Cortar** | Cortar pixels selecionados para a área de transferência |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Colar** | Colar pixels da área de transferência no quadro ativo |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Apagar** | Limpar pixels dentro da seleção ativa |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Selecionar tudo** | Selecionar todos os pixels do quadro ativo |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Desmarcar** | Limpar a máscara de seleção ativa |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Inverter seleção** | Inverter a máscara de seleção ativa |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Duplicar quadro** | Duplicar o quadro ativo na linha do tempo |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Tamanho da tela** | Abrir janela 9-Grid de redimensionamento e fixação de âncora |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Espaço</kbd> | **Reproduzir / Pausar** | Alternar reprodução da animação na linha do tempo |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Substituir cor** | Abrir janela de Substituir cor com prévia ao vivo |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Ajustar cores** | Abrir janela de Matiz / Saturação / Contraste HSV |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Rotação livre** | Abrir janela de rotação em ângulo arbitrário (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Desfazer** | Desfazer o último traço ou ação |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Refazer** | Refazer a ação desfeita anteriormente |
| <kbd>Espaço</kbd> + Arrastar / Botão do meio | **Deslocar tela** | Deslocamento suave e infinito pela tela |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Roda / <kbd>+</kbd> / <kbd>-</kbd> | **Zoom** | Zoom nítido de pixels centrado no cursor do rato |
| <kbd>1</kbd> / <kbd>2</kbd> | **Modo de vista** | Alternar entre Vista de Quadro (<kbd>1</kbd>) e Vista de Atlas (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Ajustar tela** | Ajustar automaticamente o quadro ativo ao centro da área de trabalho |
| <kbd>F1</kbd> | **Ajuda** | Abrir janela de atalhos de teclado |

---

## Primeiros passos

### Binários autónomos

Transfira binários pré-compilados e autónomos em **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** ou instale via **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Transfira `OniAnvil-1.5.0-windows-x86_64.zip`, extraia e faça duplo clique em `OniAnvil.exe`.
- **Linux**: Transfira `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portátil) ou instale o pacote Debian/Ubuntu `onianvil_1.5.0_amd64.deb`:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Transfira `OniAnvil-1.5.0-macos-universal.zip`, extraia e arraste `OniAnvil.app` para a pasta Aplicações. O binário universal executa nativamente em Apple Silicon (M1/M2/M3/M4) e Macs Intel.
- **Web**: Execute diretamente no navegador sem instalar nada: **[Abrir aplicação WebAssembly](https://rbm13s.github.io/OniAnvil/app/?lang=pt)**.
  > [!WARNING]
  > A compilação WebAssembly (navegador) tem estado **Experimental**. Devido às restrições da sandbox do navegador, diferenças de WebGL/WebGPU e limitações da área de transferência, podem ocorrer pequenas falhas gráficas ou limitações de desempenho em comparação com a versão nativa de ambiente de trabalho. Para trabalho de produção, recomendam-se vivamente as compilações nativas.

---

### Compilar a partir do código-fonte

#### Pré-requisitos
- **Toolchain Rust**: Instale o Rust (recomendado 1.88+) via [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Dependências de compilação no Linux** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Compilar e executar a versão nativa
```bash
# Clonar o repositório
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Executar o conjunto de testes
cargo test

# Compilar e executar o binário de lançamento otimizado
cargo run --release
```

#### 2. Compilar a versão WebAssembly (via Trunk)
```bash
# Instalar o destino wasm32 e o construtor Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Executar servidor local de desenvolvimento com recarga automática
trunk serve

# Compilar ficheiros otimizados em docs/app/
./build_wasm.sh        # No Linux/macOS
./build_wasm.ps1       # No Windows PowerShell
```

---

## Formato de ficheiro e arquitetura complementar

O OniAnvil evita formatos binários proprietários. Cada projeto consiste em dois ficheiros limpos e fáceis de versionar:

```
meu_personagem/
├── meu_personagem.png            # Folha de sprites PNG padrão (aberta em qualquer motor ou visualizador)
└── meu_personagem.onianvil.json  # Ficheiro auxiliar de metadados
```

O ficheiro `.onianvil.json` armazena:
- Configuração da grelha da tela: dimensões do quadro, número de colunas, número de quadros.
- Hierarquia de camadas: grupos, nomes das faixas, modos de mesclagem, máscaras de recorte, opacidade, visibilidade, bloqueio.
- Etiquetas de animação: nome, índices de início/fim, direção de reprodução (Avançar, Reverter, Vai-e-vem), durações de quadro.
- Definições de paleta: amostras ativas, variações de aparência nomeadas, índice de aparência ativo.
- Estado do esboço de referência: caminho da imagem, escala, deslocamento, rotação, opacidade, modo de camada.
- Pontos de pivô: pontos de ação personalizados, âncoras de armas e centros de colisão.

---

## Contribuições e agradecimentos

Contribuições, relatórios de erros e propostas de funcionalidades são muito bem-vindos!
1. Faça um fork do repositório no GitHub.
2. Crie um ramo de funcionalidade: `git checkout -b feature/minha-nova-funcionalidade`.
3. Faça commit das alterações: `git commit -am 'Adicionar nova ferramenta de pixel'`.
4. Envie para o ramo: `git push origin feature/minha-nova-funcionalidade`.
5. Abra um Pull Request.

### Agradecimentos
- Sprite inicial de demonstração **"Cat 2D Pixel Art"** criado por **xzany** ([página no itch.io](https://xzany.itch.io/cat-2d-pixel-art)).
- Construído com a fantástica biblioteca de interface **[egui](https://github.com/emilk/egui)** e o ecossistema gráfico **[wgpu](https://wgpu.rs/)**.
- Iconografia da interface fornecida por **[Font Awesome Free](https://fontawesome.com)** por @fontawesome (Ícones: CC BY 4.0, Fontes: SIL OFL 1.1, Código: Licença MIT).
- Paletas retro selecionadas incluem **DB8**, **DB16** e **DB32** criadas por **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) e a clássica paleta **Windows 95 (256)**.

---

## Licença e aviso legal

Este projeto está licenciado sob a **[Licença MIT](../LICENSE)**. É livre para usar, modificar, distribuir e integrar o OniAnvil em projetos comerciais e pessoais de desenvolvimento de jogos.

### Isenção de garantia e limitação de responsabilidade
> [!IMPORTANT]
> O **OniAnvil** é distribuído **gratuitamente**, **"TAL COMO ESTÁ"** e **"CONFORME DISPONÍVEL"**, sem garantias ou condições de qualquer tipo, expressas ou implícitas.
>
> Em nenhuma circunstância os autores, detentores de direitos de autor ou colaboradores serão responsabilizados por quaisquer danos diretos, indiretos, incidentais, especiais, exemplares ou consequentes (incluindo, sem limitação, perda de dados, corrupção de ficheiros, falha de hardware, lucros cessantes ou interrupção de negócios) decorrentes do uso ou da incapacidade de usar este software, mesmo que avisados da possibilidade de tais danos. Assume toda a responsabilidade e risco pela utilização deste programa.
