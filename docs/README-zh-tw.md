<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil 標誌" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**圍繞遊戲就緒圖集打造的像素精靈與描圖紙（Onion-Skin）動畫工作室**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-經典人體工學35-套佈景主題37-種語言與當機復原)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#快速開始)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=zh-tw)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 在瀏覽器中體驗 OniAnvil (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=zh-tw)** *(⚠️ 實驗性建置：可能存在 WebGL/WASM 限制與錯誤)* • **[🌐 官方文件網站](https://rbm13s.github.io/OniAnvil/zh-tw.html)**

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
[Türkçe](README-tr.md) •
[Ελληνικά](README-el.md) •
[简体中文](README-zh-cn.md) •
**繁體中文** •
[日本語](README-ja.md) •
[한국어](README-ko.md)

</div>

---

## 目錄

- [簡介](#簡介)
- [核心亮點一覽](#核心亮點一覽)
- [螢幕截圖與視覺導覽](#螢幕截圖與視覺導覽)
- [完整工具參考（18 個工具）](#完整工具參考18-個工具)
- [功能說明文件](#功能說明文件)
  - [1. 圖集優先架構與無鎖定儲存](#1-圖集優先架構與無鎖定儲存)
  - [2. 圖層群組、16 種混合模式、剪裁遮罩與時間軸](#2-圖層群組16-種混合模式剪裁遮罩與時間軸)
  - [3. 即時動畫預覽與全螢幕模式](#3-即時動畫預覽與全螢幕模式)
  - [4. 描圖紙（Onion Skin）與過渡影格補間](#4-描圖紙onion-skin與過渡影格補間)
  - [5. 參考草圖底圖與「將參考草圖烘焙為像素畫」](#5-參考草圖底圖與將參考草圖烘焙為像素畫)
  - [6. 程序化特效與動畫生成器](#6-程序化特效與動畫生成器)
  - [7. 精準選取、RotSprite 與 Scale2x](#7-精準選取rotsprite-與-scale2x)
  - [8. 像素濾鏡、即時特效與實驗性觸控筆選單](#8-像素濾鏡即時特效與實驗性觸控筆選單)
  - [9. 調色盤管理、角色造型與色階漸層](#9-調色盤管理角色造型與色階漸層)
  - [10. 智慧圖集打包、.aseprite 雙向相容與遊戲引擎匯出](#10-智慧圖集打包aseprite-雙向相容與遊戲引擎匯出)
  - [11. 經典人體工學、35 套佈景主題、37 種語言與當機復原](#11-經典人體工學35-套佈景主題37-種語言與當機復原)
  - [12. 磚塊地圖與磚塊集工作室](#12-磚塊地圖與磚塊集工作室)
  - [13. 內建桌面端 MCP 伺服器（40 個 AI 代理工具與 PNG 視覺）](#13-內建桌面端-mcp-伺服器40-個-ai-代理工具與-png-視覺)
- [操作與鍵盤快捷鍵](#操作與鍵盤快捷鍵)
- [快速開始](#快速開始)
  - [獨立執行檔](#獨立執行檔)
  - [從原始碼編譯](#從原始碼編譯)
- [檔案格式與伴隨架構](#檔案格式與伴隨架構)
- [貢獻與鳴謝](#貢獻與鳴謝)
- [授權條款](#授權條款與免責聲明)

---

## 簡介

**OniAnvil**（*源自 **Oni**on-Skinning 描圖紙 + **Anvil** 精靈鍛造台*）是一款以 Rust 編寫的快速、開源像素藝術與精靈動畫工作室。它透過硬體加速（`wgpu`）在 Windows、Linux 與 macOS Universal 上原生執行，並支援透過 WebAssembly（`glow`）在現代瀏覽器中免安裝使用。

多數精靈編輯器將動畫視為孤立的圖層，必須在送入遊戲引擎前手動合併、切片並重新打包。**OniAnvil 採用圖集優先架構：**精靈圖集紋理（`atlas_rgba`）始終是唯一的真實來源。影格、圖層群組、混合模式、動畫標籤、九宮格邊距與遊戲動作點皆與圖集保持即時同步。

## 核心亮點一覽

- **經典、無干擾介面**：熟悉的工作區配置（左側 18 個圖示優先工具、中央畫布、右側即時預覽與調色盤、下方多軌時間軸）、<kbd>Tab</kbd> 專注模式、可搜尋的**命令面板**以及附帶衝突偵測的完整快捷鍵重設。
- **極速、輕量、跨平台**：Rust 原生瞬間啟動、漸進式像素完美（Pixel-Perfect）繪製、支援 **Windows / Linux（`.tar.gz` 與 `.deb`）/ macOS Universal / 瀏覽器（WASM）**、**37 種原生語言**以及 **35 套通過 WCAG AA 對比度驗證的佈景主題**。
- **描圖紙與過渡影格補間**：多影格殘影（前後影格獨立著色、不透明度衰減、首尾循環），搭配 **4 種影格內插演算法**（*像素流*、*連貫運動*、*仿色變形*、*交叉溶解*）。
- **參考底圖與彈性草圖點陣化**：臨摹 PNG/JPEG/WebP 參考圖（`1:1 像素`、縮放、旋轉、不透明度），或使用 **7 種採樣模式**、**10 種仿色演算法**與色度鍵去背將概念圖/AI 原畫直接烘焙為銳利像素精靈。
- **程序化特效、2.5D 光照與物理生成器**：無縫循環**火焰 / 特效生成器**（支援動作點追蹤）、**布料物理特效**、**2.5D 光照與材質引擎**（可繪製深度/發光/傾斜貼圖與最多 4 盞貼齊調色盤的彩色光源）、**精靈碰撞物理粒子**、**風格化像素文字**、**斬擊弧線**、*受擊閃白*、*殘影*、*自動待機*、*色彩循環*、*地面陰影*，以及支援即時預覽的**循環位移（Offset Canvas with Wrap）**。
- **磚塊地圖與磚塊集工作室**：像素圖層與磚塊地圖雙向轉換，在 `磚塊` / `像素` 模式間切換（編輯磚塊像素即時更新整張地圖上的所有實例），支援磚塊筆刷翻轉/旋轉（`水平`/`垂直`/`90°`）、磚塊去重（支援對稱比對的`合併重複項`、`移除未使用項`）以及磚塊集圖塊表或 JSON 匯出。
- **專業圖層堆疊、`.aseprite` 雙向相容與 WebM 匯出**：巢狀**圖層群組**、**16 種混合模式**、**剪裁遮罩**、逐格**儲存格不透明度**、二進位 `.aseprite` / `.ase` **匯入與匯出**、純 Rust **WebM 影片匯出**、智慧圖集去重、Godot `.tres`、`APNG`、`GIF`、`.ico`/`.cur` 與批次 `.zip` 匯出。
- **內建桌面端 MCP 伺服器（40 個 AI 工具）**：本機 `127.0.0.1:7842/mcp` Model Context Protocol 伺服器，提供 **40 個工具**、**PNG 視覺**、背景橋接、可選 Bearer 權杖驗證與完整 Undo/Redo，讓 AI 代理（Claude、Cursor、Antigravity）安全地檢視、繪製、製作動畫與匯出精靈。
- **內建安全防護**：無阻塞 **45 秒背景自動儲存**與當機復原、原子化 `.png` + `.onianvil.json` 寫入、多分頁文件以及**歷史紀錄**復原/重做。

---

## 螢幕截圖與視覺導覽

> 🎬 **線上觀看影片示範：** 全部 8 個工作流、工具與生成器示範的互動式 HTML5 播放器位於 **[rbm13s.github.io/OniAnvil/zh-tw.html#videos](https://rbm13s.github.io/OniAnvil/zh-tw.html#videos)**（或直接檢視 [`video/`](video) 目錄）：
> [工作流與描圖紙](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [草圖烘焙為像素畫](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [過渡影格補間](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [火焰特效](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [斬擊弧線](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [程序化動畫](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 平鋪與對稱](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [貝茲曲線](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. 主畫布與工作室工作區
*高效能像素工作區，具備硬體加速檢視區、多軌時間軸、即時動畫預覽、調色盤色票與精準工具列。*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil 主工作區深色主題" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil 主工作區淺色主題" width="950" />
</p>

<br/><br/>

### 2. 多軌動畫時間軸
*非線性多軌時間軸，支援堆疊圖層軌道（`V1, V2...`）、連結幀實例（`🔗`）、延遲倍率以及帶色彩標記的命名動畫標籤。*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil 多軌時間軸" width="950" />
</p>

<br/><br/>

### 3. 精準工具與上下文操作列
*完整的 18 工具繪圖套件，支援圖示優先的單欄與雙欄停靠模式（`34×28` 圖示按鈕附懸停提示），搭配簡潔的上下文工具列（筆刷大小、像素完美、鎖定 Alpha、對稱繪製與檢視切換）。*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil 上下文工具列" width="750" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 雙欄工具面板" />
</p>

<br/><br/>

### 4. 即時動畫預覽與全螢幕預覽
*獨立即時播放面板，支援標籤篩選、倒放/乒乓模式、可變 FPS、縮放/捲動控制以及裁切的**全螢幕預覽**視窗（`配合大小` / 縮放）。*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil 即時預覽" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil 即時預覽縮放" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="全螢幕精靈預覽" />
</p>

<br/><br/>

### 5. 調色盤管理、換色與色階漸層
*完善的色彩引擎，提供前景色/背景色票、自動兩點色階漸層生成以及命名調色盤造型切換。*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil 調色盤與造型" />
</p>

<br/><br/>

### 6. 參考草圖臨摹與進階「將草圖烘焙為像素畫」
*將概念草圖或相片作為底圖/覆蓋層載入，支援變形控制、調色盤貼齊智慧取色以及多影格描圖紙殘影。*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil 參考草圖與描圖紙" />
</p>

<br/>

#### 將參考草圖烘焙為像素畫（概念圖與 AI 原畫點陣化工具）
*將參考草圖或 AI 原畫直接轉換為銳利像素精靈：支援 **7 種精準採樣演算法**（主色優先、中位數、對比度優先、最大彩度、高斯、區域平均、中心點）、**10 種仿色模式**（Bayer 2×2/4×4/8×8、Floyd-Steinberg、Atkinson、Burkes、Sierra Lite、Stucki、藍雜訊、掃描線）並附帶輪廓邊緣保護，以及色度鍵（Chroma Key）去背（同時支援像素化結果與原圖採樣）。*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="草圖烘焙對話框" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="草圖烘焙即時預覽" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="7 種採樣模式" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 種仿色模式" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="去背與色彩微調" />
</p>

<br/><br/>

### 7. 軸心點與碰撞動作點
*透過互動式畫布控點定義精靈原點中心及自訂命名遊戲動作點（武器掛點、彈道發射口、頭部、腳步等）。*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil 軸心點與動作點" />
</p>

<br/><br/>

### 8. 精靈圖集切片器、九宮格縮放與互動式九宮格預覽
*自動精靈邊界偵測切片、九宮格 UI 邊距設定，以及附帶一鍵 JSON 複製的互動式九宮格拉伸預覽。*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil 精靈圖集切片器" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 九宮格邊距編輯器" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="互動式九宮格預覽" />
</p>

<br/><br/>

### 9. 即時影像特效與像素濾鏡（支援即時預覽）
*所有特效對話框皆支援畫布即時預覽、互動式滴管、曲線/色調分離/去飽和/去斑像素濾鏡以及無損取消。*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="像素濾鏡" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="外框生成器" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="取代顏色" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="色相飽和度對比度" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="卷積矩陣濾鏡" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="重新對應至調色盤" />
</p>

<br/><br/>

### 10. 程序化特效與動畫生成器
*生成支援動作點追蹤的無縫循環火焰/煙霧/電漿特效、受擊閃白 / 殘影 / 自動待機 / 色彩循環 / 地面陰影、斬擊弧線，以及帶即時預覽的循環位移畫布。*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="火焰 / 特效生成器" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="程序化動畫生成器" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="斬擊弧線生成器" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="循環位移畫布" />
</p>

<br/><br/>

### 11. 畫布網格與背景模式
*在像素網格、圖塊網格、深色棋盤格、淺色棋盤格與自訂純色背景之間無縫切換。*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="像素網格與深色棋盤格" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="淺色棋盤格" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="自訂純色背景" />
</p>

<br/><br/>

### 12. 開新專案精靈
*建立專案時設定畫布尺寸、影格數、欄網格配置，並從超過 20 種經典復古調色盤中挑選。*
<p align="center">
  <img src="screenshots/new_project.png" alt="開新專案精靈" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="開新專案調色盤" />
</p>

<br/><br/>

### 13. 35 套經典復古與現代佈景主題
*包含 DaisyUI 風格視覺色點預覽、精簡可捲動下拉選單、工作室深色/淺色、CRT 琥珀/綠色/青色螢光幕、經典主機（PlayStation 1、Game Boy、SNES、Dreamcast、Mega Drive）以及設計師主題。*
<p align="center">
  <img src="screenshots/themes.png" alt="佈景主題選單" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT 琥珀主題" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX 主題" />
</p>

<br/><br/>

### 14. 選單系統、命令面板與可設定快捷鍵
*圖示對齊的精簡頂部選單（`檔案`、`編輯`、`選取`、`濾鏡`、`觸控筆`、`生成`、`檢視`、`語言`、`說明`）、可搜尋命令面板、附帶衝突保護的完整快捷鍵自訂，以及單頁分組快捷鍵速查表。*
<p align="center">
  <img src="screenshots/file_menu.png" alt="檔案選單" />
  <img src="screenshots/edit_menu.png" alt="編輯選單" />
  <img src="screenshots/select_menu.png" alt="選取選單" />
  <img src="screenshots/filters_menu.png" alt="濾鏡選單" />
  <img src="screenshots/pen_menu.png" alt="觸控筆選單（實驗性）" />
  <img src="screenshots/generate_menu.png" alt="生成選單" />
  <img src="screenshots/view_menu.png" alt="檢視選單" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="命令面板" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="設定快捷鍵" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="鍵盤快捷鍵說明視窗" />
</p>

<br/><br/>

### 15. 九宮格畫布尺寸調整（錨點釘選）
*互動式 9 點方向錨點網格（<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>），可將像素內容釘選至任意象限或中心以擴展或裁切畫布。*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="九宮格畫布尺寸調整對話框" />
</p>

<br/><br/>

### 16. 動畫過渡影格補間與運動合成
*使用 4 種專用運動演算法（像素流向量位移、剛體連貫運動聚類追蹤、仿色變形、交叉溶解）合成過渡影格，支援即時播放預覽。*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="過渡影格生成器對話框" />
</p>

</div>

---

## 完整工具參考（18 個工具）

OniAnvil 內建 18 個精準繪圖、筆刷、幾何形狀、選取與中繼資料工具。圖示採用開源的 **Font Awesome Free** 圖示庫繪製 *（圖示：CC BY 4.0，字型：SIL OFL 1.1）*。

| 工具 | 圖示 | 快捷鍵 | 筆刷大小 | 像素完美 | 說明 |
|:---|:---:|:---:|:---:|:---:|:---|
| **鉛筆** | ✏️ | <kbd>B</kbd> | 1..32 px | 是 | 主要繪圖工具，支援漸進式**像素完美**轉角清理、選取範圍自訂圖章筆刷（<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>）及圖章旋轉。 |
| **橡皮擦** | 🧹 | <kbd>E</kbd> | 1..32 px | 是 | 將像素清除為透明（`[0, 0, 0, 0]`），1px 下支援像素完美及右鍵顏色取代。 |
| **滴管** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | 否 | 左鍵採樣前景色，右鍵採樣背景色，支援畫布、圖層與參考草圖取色。 |
| **油漆桶** | 🪣 | <kbd>G</kbd> | 無 | 否 | 基於佇列的 BFS 區域填滿，支援可調顏色容許度（`0..=255`）與選取範圍限制。 |
| **漸層** | 🌈 | <kbd>G</kbd> *(切換)* | 無 | 否 | 在前景色與背景色之間建立線性、放射狀或角度漸層，內建預設集與 Bayer/仿色選項。 |
| **直線** | 📏 | <kbd>L</kbd> | 1..16 px | 否 | Bresenham 直線工具，支援即時拖曳預覽及 <kbd>Shift</kbd> 45°/90° 角度鎖定。 |
| **曲線** | 〰️ | <kbd>C</kbd> | 1..16 px | 是 | 三點二次貝茲曲線（1px 下支援像素完美）。 |
| **矩形** | ⬜ | <kbd>U</kbd> | 1..16 px | 否 | 邊框或實心矩形。按住 <kbd>Shift</kbd> 繪製 1:1 正方形。 |
| **橢圓** | ⭕ | <kbd>O</kbd> | 1..16 px | 否 | 中點橢圓與正圓繪製。按住 <kbd>Shift</kbd> 繪製正圓。 |
| **仿色筆刷** | 🏁 | <kbd>D</kbd> | 1..32 px | 否 | 使用前景色與背景色交替繪製棋盤格仿色矩陣圖樣。 |
| **光影工具** | 🌓 | <kbd>S</kbd> | 1..32 px | 否 | 沿著目前調色盤色階進行漸進式減淡（變亮）與加深（變暗）著色。 |
| **噴槍** | 💨 | <kbd>Y</kbd> | 1..32 px | 否 | 可調密度與半徑的隨機像素噴灑畫筆，支援平鋪邊界環繞。 |
| **塗抹** | 👆 | <kbd>K</kbd> | 1..32 px | 否 | 預乘 Alpha 安全的像素塗抹，柔和混色且不產生暗邊光暈。 |
| **散佈** | ✨ | <kbd>J</kbd> | 1..32 px | 否 | 沿筆觸隨機散佈筆刷斑點或擷取的自訂圖章，支援抖動與旋轉。 |
| **矩形選取** | ⬚ | <kbd>M</kbd> | 無 | 否 | 帶螞蟻線動畫的矩形選取框，支援新增/減去/交集修飾鍵與拖曳移動。 |
| **套索選取** | ➰ | <kbd>Q</kbd> | 無 | 否 | 徒手多邊形套索，採用非零環繞掃描線填滿，妥善處理自交迴圈。 |
| **魔術棒** | 🪄 | <kbd>W</kbd> | 無 | 否 | 選取相連或全域相同顏色的像素，支援可調 RGB 容許度。 |
| **軸心與動作點** | 🎯 | <kbd>P</kbd> | 無 | 否 | 互動式放置精靈原點（`0..=fw`, `0..=fh`）與命名遊戲動作點（`weapon`、`head`、`emitter` 等）。 |

---

## 功能說明文件

### 1. 圖集優先架構與無鎖定儲存

在 OniAnvil 中，主紋理圖集（`atlas_rgba`）直接代表遊戲引擎載入的真實精靈圖集紋理：
- **單一影格模式（`1`）**：專注編輯單一使用中動畫影格，同時即時更新其在圖集中的儲存格。
- **圖集概覽模式（`2`）**：顯示完整精靈圖集網格，便於全域對齊檢查與批次修改。
- **雙檔伴隨儲存**：專案儲存為標準的無損 `.png` 精靈圖集外加輕量的 `.onianvil.json` 伴隨檔案，用以儲存圖層群組、混合模式、動畫標籤、延遲倍率、軸心點、九宮格邊距與調色盤造型。
- **九宮格畫布尺寸調整、重排網格與自動裁切**：透過 9 個方向錨點擴展或裁切畫布（<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>），並在 `編輯` 選單中重排網格尺寸或自動修剪多餘空白邊界。

### 2. 圖層群組、16 種混合模式、剪裁遮罩與時間軸

底部時間軸將非線性編輯（NLE）多軌影格管理與專業合成控制融為一體：
- **圖層群組與階層**：透過縮排/移出控制項將圖層整理進可摺疊的圖層群組資料夾。
- **16 種混合模式、剪裁遮罩與儲存格不透明度**：支援正常、色彩增值、濾色、覆蓋、變暗、變亮、加亮顏色、加深顏色、實光、柔光、差異化、排除、色相、飽和度、顏色與明度混合模式；支援向下剪裁遮罩；無需複製軌道即可調整逐格儲存格不透明度。
- **軌道與影格控制**：顯示/隱藏、編輯鎖定、向下合併、延遲倍率（`2×`、`3×`）、連結幀實例（`🔗`）、彩色動畫標籤（`idle`、`walk`、`attack`）以及正放 / 倒放 / 乒乓播放（`1..=120` FPS）。

### 3. 即時動畫預覽與全螢幕模式

- **即時預覽面板**：獨立於畫布縮放/平移即時播放動畫，支援標籤篩選、變速播放、縮放/捲動控制及同步檢視區背景（深/淺棋盤格、自訂純色或洋紅 `#FF00FF`）。
- **全螢幕精靈預覽**：無干擾全螢幕預覽視窗，支援 `配合大小` / 縮放倍率，用於檢查剪影與動畫節奏。

### 4. 描圖紙（Onion Skin）與過渡影格補間

- **進階描圖紙**：前後影格獨立著色、可調不透明度衰減曲線、首尾影格循環環繞以及 <kbd>Space</kbd> 快速偷看。
- **過渡影格補間（實驗性）**：使用 **4 種運動演算法**在兩個關鍵姿勢之間合成過渡影格：
  - **像素流**（向量位移軌跡），
  - **連貫運動**（保留完整剪影的剛體聚類追蹤），
  - **仿色變形**（有序 Bayer 過渡），
  - **交叉溶解**（平滑 Alpha 混合），
  支援雙向 / 正向 / 反向流動模式、僅目前圖層或全部圖層範圍以及互動式播放預覽。

### 5. 參考草圖底圖與「將參考草圖烘焙為像素畫」

- **參考圖層**：將 PNG、JPEG 或 WebP 參考圖作為底圖或覆蓋層載入，支援縮放、位移、旋轉、不透明度、`1:1 像素` 切換以及調色盤貼齊滴管取色。
- **將參考草圖烘焙為像素畫**：使用 **7 種採樣模式**（*主色*、*中位數*、*對比度優先*、*最大彩度*、*高斯*、*區域平均*、*中心點*）、附帶輪廓邊緣保護的 **10 種仿色演算法**（*Bayer 2×2/4×4/8×8*、*Floyd-Steinberg*、*Atkinson*、*Burkes*、*Sierra Lite*、*Stucki*、*藍雜訊*、*掃描線*）、色度鍵去背（支援在原圖或像素化結果上進行泛洪或全域去背）以及對比度/飽和度微調，將概念畫或 AI 圖像轉換為銳利像素精靈。

### 6. 程序化特效與動畫生成器

- **火焰 / 特效生成器**：內建預設集、仿色、風力/亂流滑桿、`動作點` 發射器追蹤以及一鍵烘焙至新圖層的無縫循環火焰、煙霧與電漿效果。
- **布料物理特效（Cloth Physics FX）**：內建 5 套預設集、可於預覽圖上直接互動放置固定釘、風力/波浪/陣風物理模擬、動態褶皺著色、調色盤貼齊，以及無縫 `4/6/8/12/16` 影格循環烘焙，輕鬆製作披風、旗幟、條幅、頭髮與裙擺動畫。
- **2.5D 光照與材質引擎**：自動倒角與可繪製深度/浮雕/傾斜貼圖（`凸起`、`平坦`、`凹陷`、`發光`、`傾斜`），支援最多 **4 盞可拖曳彩色光源**（嚴格量化至目前調色盤）、5 種程序化微浮雕材質（`石材`、`金屬`、`木材`、`磚牆`、`鱗片`），以及 `靜態 / 環繞 / 掃光 / 脈衝` 無縫動態光循環烘焙。
- **精靈碰撞物理粒子生成器**：內建 6 套預設集（`火花`、`雨滴`、`雪花`、`塵埃`、`史萊姆`、`餘燼`）、4 種發射器（`點`、`線`、`圓`、`精靈邊緣`）、針對不透明精靈輪廓與地面的子步長像素碰撞及表面法線反彈、三色生命週期漸層、調色盤貼齊與無縫循環烘焙。
- **風格化像素文字**：內建 3 款純 Rust 像素完美點陣字體（支援完整拉丁文與西里爾文的 `Classic 5×7`、`Compact 3×5`、`Bold 7×7`）、5 套風格預設集（`街機金字`、`RPG 對話`、`賽博霓虹`、`傷害跳字`、`石刻浮雕`）、附帶 Bayer 2×2 仿色的漸層、外框、陰影以及可選波浪動畫。
- **程序化動畫生成器**：直接向圖集生成 *受擊閃白*、*殘影*、*自動待機*、*色彩循環* 與 *地面陰影* 動畫。
- **斬擊弧線生成器**：合成近戰武器揮砍弧線，可自訂掃掠角度、粗細與淡出。
- **循環位移畫布**：帶即時預覽的水平/垂直循環像素位移，輕鬆製作無縫平鋪紋理。

### 7. 精準選取、RotSprite 與 Scale2x

- **選取套件**：矩形選取框、非零環繞掃描線多邊形套索、魔術棒、擴張 / 收縮 / 邊框（圓形、方形、菱形）、反向選取、清除以及跨影格系統剪貼簿複製/剪下/貼上。
- **像素安全變形**：基於 **RotSprite** 或最近鄰的任意角度旋轉（<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>）以及無模糊的 **Scale2x** 放大。
- **畫布人體工學**：鎖定 Alpha、暫時水平翻轉檢視（<kbd>Alt</kbd>+<kbd>F</kbd>）、尺規與參考線（<kbd>Ctrl</kbd>+<kbd>R</kbd>），以及 **8 向 / 對角對稱**搭配 `3×3`、水平、垂直無縫平鋪繪製。

### 8. 像素濾鏡、即時特效與實驗性觸控筆選單

- **像素濾鏡**：曲線（RGB 及 R/G/B 色版）、色調分離、去飽和（Rec.709 亮度）與去斑，皆支援即時畫布預覽。
- **即時特效**：帶畫布/調色盤滴管的取代顏色（<kbd>Shift</kbd>+<kbd>R</kbd>）、HSV 色彩調整（<kbd>Ctrl</kbd>+<kbd>U</kbd>）、自動外框生成器（外框/內框、圓形/方形/菱形連接）、3×3 卷積核心（模糊、銳利化、邊緣偵測、浮雕）以及一鍵清理孤立像素。
- **觸控筆選單（實驗性）**：獨立頂部選單，集中管理繪圖板壓感動態（大小 / 不透明度）、筆刷防抖滑桿與數值輸入以及筆刷預設集。

### 9. 調色盤管理、角色造型與色階漸層

- **25+ 內建調色盤**：DawnBringer（DB8、DB16、DB32）、Windows 95、Game Boy、PICO-8、C64、NES、Endesga 32、Solarized、Sweetie 16 等。
- **匯入與匯出**：支援 `.gpl`、`.pal`、`.hex`、Adobe Color Table（`.act`）以及 `.png` 色票。
- **角色造型（換色方案）與色階**：定義命名造型（預設、黃金、暗影等）實現全圖集即時換色、帶仿色的重新對應至調色盤，以及自動兩點色階漸層生成。

### 10. 智慧圖集打包、.aseprite 雙向相容與遊戲引擎匯出

- **智慧圖集打包器**：裁切空白邊距、2 的次方（POT）尺寸對齊、邊緣像素延伸（消除紋理滲色）、**跳過空白影格**以及**相同影格去重儲存**並精準重新對應標籤與切片。
- **二進位 `.aseprite` / `.ase` 匯入與匯出**：完整支援圖層、圖層群組、連結幀、混合模式、影格時間、標籤與切片（8 位元索引色及 RGBA）。
- **引擎與資源匯出**：純 Rust **WebM 影片匯出**（附帶畫質/縮放/FPS 預設的 `.webm` VP8 編碼器）、Godot 4 `SpriteFrames`（`.tres`）、標準精靈圖集 JSON、動態 `GIF`（支援背景清除）、動態 `APNG`、Windows `.ico` / `.cur`（含軸心點熱點）、PNG 序列 `.zip` 以及依動畫標籤、圖層或九宮格切片**批次匯出（.zip）**。
- **精靈圖集切片器與互動式九宮格**：從原始圖集自動偵測影格邊界，並透過一鍵 JSON 匯出測試可縮放的九宮格 UI 元件。

### 11. 經典人體工學、35 套佈景主題、37 種語言與當機復原

- **命令面板與自訂快捷鍵**：透過命令面板搜尋任意操作，附帶衝突保護地重設快捷鍵，並在單頁分組快捷鍵總覽視窗（<kbd>F1</kbd>）中檢視所有綁定。
- **專注模式與多分頁**：使用 <kbd>Tab</kbd> 隱藏所有面板，在分頁中同時處理多個專案，並從啟動畫面或 `檔案 → 開啟最近專案` 快速存取歷史檔案。
- **35 套佈景主題與 37 種語言**：工作室深色/淺色、系統主題（自動同步淺色時間軸）、CRT 終端機以及復古主機/PC 主題——全部通過 WCAG AA 對比度檢查——並提供 **37 種語言的完整原生介面翻譯**。
- **自動儲存與歷史紀錄**：45 秒無阻塞背景自動儲存與當機復原、原子化伴隨寫入以及歷史紀錄復原/重做。

### 12. 磚塊地圖與磚塊集工作室

- **雙向圖層轉換**：將任意像素圖層轉換為 `8×8`、`16×16`、`24×24` 或 `32×32` 磚塊地圖，並支援附帶完整 Undo 的一鍵烘焙回像素（目前圖層或新建圖層）。
- **即時同步的 `磚塊` 與 `像素` 模式**：在 `磚塊模式` 下支援 `水平翻轉`、`垂直翻轉` 與 `旋轉 90°` 放置、擦除和吸取磚塊；在 `像素模式` 下直接繪製單一磚塊的像素，整張地圖上的所有實例即時同步更新。
- **磚塊集最佳化與匯出**：透過**合併重複項**去重（可選比對翻轉/旋轉對稱磚塊）、透過**移除未使用項**清理冗餘磚塊、複製精簡的 **Tilemap JSON**，或將最佳化後的**磚塊集圖塊表**烘焙至新圖層。

### 13. 內建桌面端 MCP 伺服器（40 個 AI 代理工具與 PNG 視覺）

OniAnvil 桌面版內建本機 **Model Context Protocol (MCP)** 伺服器（`說明 → MCP 伺服器 (AI 代理)...`），讓 AI 程式設計與美術代理（Claude、Cursor、Antigravity 以及任意 MCP 客戶端）能安全地檢視、繪製、製作動畫、套用濾鏡並匯出已開啟的精靈專案。

- **本機優先且安全**：嚴格綁定於 `127.0.0.1:7842/mcp`（Streamable HTTP + JSON-RPC 2.0，`GET /health`），預設關閉，支援可選 **Bearer 權杖**驗證，即時顯示**近期代理活動**稽核紀錄，內建一鍵**複製 MCP 設定 JSON** 按鈕，執行背景橋接確保視窗未聚焦時代理仍可正常運作，並將每個修改類工具納入完整 **Undo/Redo** 堆疊。

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| 分類 | 數量 | 已實作的 MCP 工具 |
|:---|:---:|:---|
| **專案、導覽與歷史** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **視覺與像素檢視** | 3 | `render_frame_png` *（base64 PNG 圖像內容）*, `render_spritesheet_png` *（base64 PNG 圖集）*, `get_frame_pixels` |
| **繪圖圖元與像素網格** | 6 | `set_pixels`, `draw_pixel_grid` *（ASCII 調色盤像素畫）*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **影格操作與變形** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **圖層與混合** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *（可見性、不透明度、混合模式、鎖定）*, `move_layer`, `merge_layer_down` |
| **調色盤** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **濾鏡、程序化特效與補間** | 3 | `apply_filter` *（outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray）*, `run_proc_anim` *（hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling）*, `generate_inbetween` |
| **軸心點、掛點與匯出** | 3 | `set_pivot`, `set_action_point`, `export_asset` *（png, gif, apng, webm, aseprite, godot_tres, json）* |

---

## 操作與鍵盤快捷鍵

> [!NOTE]
> 在 macOS 上，下方標示 **<kbd>Ctrl</kbd>** 的位置請使用 **<kbd>Command (⌘)</kbd>**。

| 快捷鍵 | 工具 / 操作 | 說明 |
|:---|:---|:---|
| <kbd>B</kbd> | **鉛筆** | 1px 精準繪製，支援像素完美模式 |
| <kbd>E</kbd> | **橡皮擦** | 將像素清除為透明 |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **滴管** | 從畫布像素或參考草圖採樣顏色 |
| <kbd>G</kbd> | **油漆桶 / 漸層** | 在油漆桶填滿與仿色漸層之間切換 |
| <kbd>L</kbd> | **直線** | 帶即時預覽與 Shift 角度吸附的直線繪製 |
| <kbd>C</kbd> | **曲線** | 三點二次貝茲曲線工具 |
| <kbd>U</kbd> | **矩形** | 幾何矩形與正方形邊框/填滿 |
| <kbd>O</kbd> | **橢圓** | 幾何橢圓與正圓邊框/填滿 |
| <kbd>D</kbd> | **仿色筆刷** | 繪製棋盤格仿色矩陣圖樣 |
| <kbd>S</kbd> | **光影工具** | 沿調色盤色階漸進式變亮 / 加深 |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **噴槍 / 塗抹 / 散佈** | 紋理噴灑、預乘塗抹與自訂圖章散佈 |
| <kbd>M</kbd> | **矩形選取** | 帶螞蟻線邊框的矩形區域選取 |
| <kbd>Q</kbd> | **套索選取** | 徒手實心多邊形選區 |
| <kbd>W</kbd> | **魔術棒** | 選取相連相同顏色區域 |
| <kbd>P</kbd> | **軸心點** | 設定精靈原點與動作點 |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **專注模式 / 翻轉檢視** | 隱藏側邊面板（<kbd>Tab</kbd>）或水平鏡像畫布檢視（<kbd>Alt</kbd>+<kbd>F</kbd>） |
| <kbd>X</kbd> | **交換顏色** | 交換前景色與背景色 |
| <kbd>[</kbd> / <kbd>]</kbd> | **筆刷大小** | 減小 / 增大筆刷大小（`1..=32`） |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **複製** | 複製選取像素至系統剪貼簿 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **剪下** | 剪下選取像素至系統剪貼簿 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **貼上** | 將剪貼簿像素貼上至目前使用中影格 |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **清除** | 清除使用中選取範圍內的像素 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **全選** | 選取目前使用中影格的所有像素 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **取消選取** | 清除目前選取遮罩 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **反向選取** | 反轉目前選取遮罩 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **重製影格** | 在時間軸中重製目前使用中影格 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **畫布尺寸** | 開啟九宮格畫布尺寸調整與錨點釘選對話框 |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **播放 / 暫停** | 切換時間軸動畫播放 |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **取代顏色** | 開啟帶即時預覽的取代顏色對話框 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **色彩調整** | 開啟 HSV 色相 / 飽和度 / 對比度對話框 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **自訂角度旋轉** | 開啟任意角度旋轉對話框（RotSprite） |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **復原** | 復原上一次畫布筆觸或工具操作 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **重做** | 重做先前復原的操作 |
| <kbd>Space</kbd> + 拖曳 / 滑鼠中鍵 | **平移畫布** | 在畫布座標系中平滑無限平移 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + 滾輪 / <kbd>+</kbd> / <kbd>-</kbd> | **縮放** | 以滑鼠游標為中心的像素級銳利縮放 |
| <kbd>1</kbd> / <kbd>2</kbd> | **檢視模式** | 在單一影格檢視（<kbd>1</kbd>）與圖集檢視（<kbd>2</kbd>）之間切換 |
| <kbd>F</kbd> | **配合畫布** | 自動將使用中影格置中縮放至工作區 |
| <kbd>F1</kbd> | **說明** | 開啟鍵盤快捷鍵參考視窗 |

---

## 快速開始

### 獨立執行檔

從 **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** 下載預先編譯的獨立執行檔，或透過 **[itch.io](https://rbm13s.itch.io/onianvil)** 安裝：

- **Windows**：下載 `OniAnvil-1.5.0-windows-x86_64.zip`，解壓縮後雙擊 `OniAnvil.exe`。
- **Linux**：下載 `OniAnvil-1.5.0-linux-x86_64.tar.gz`（免安裝版）或安裝 Debian/Ubuntu 套件 `onianvil_1.5.0_amd64.deb`：
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**：下載 `OniAnvil-1.5.0-macos-universal.zip`，解壓縮後將 `OniAnvil.app` 拖入「應用程式」資料夾。通用二進位檔原生支援 Apple Silicon（M1/M2/M3/M4）與 Intel Mac。
- **Web**：無需安裝，直接在瀏覽器中執行：**[啟動 WebAssembly 應用程式](https://rbm13s.github.io/OniAnvil/app/?lang=zh-tw)**。
  > [!WARNING]
  > WebAssembly（瀏覽器）版本處於 **實驗性** 狀態。受限於瀏覽器沙盒機制、WebGL/WebGPU 差異與剪貼簿權限限制，與原生桌面版相比可能會遇到輕微圖形異常或效能瓶頸。正式生產工作強烈建議使用原生桌面版本。

---

### 從原始碼編譯

#### 環境需求
- **Rust 工具鏈**：透過 [rustup.rs](https://rustup.rs/) 安裝 Rust（建議 1.88+）：
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux 編譯相依套件**（Debian/Ubuntu）：
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. 編譯並執行原生桌面版本
```bash
# 複製儲存庫
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# 執行測試套件
cargo test

# 編譯並執行最佳化發行版本
cargo run --release
```

#### 2. 編譯 WebAssembly 版本（透過 Trunk）
```bash
# 安裝 wasm32 編譯目標與 Trunk 建置工具
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# 啟動支援熱重載的本機開發伺服器
trunk serve

# 建置最佳化發行檔案至 docs/app/
./build_wasm.sh        # Linux/macOS
./build_wasm.ps1       # Windows PowerShell
```

---

## 檔案格式與伴隨架構

OniAnvil 拒絕專有二進位鎖定格式。每個專案由兩個清晰、可進行版本控制的檔案組成：

```
my_character/
├── my_character.png            # 標準 PNG 精靈圖集（可在任何引擎或看圖軟體中開啟）
└── my_character.onianvil.json   # 伴隨中繼資料檔案
```

`.onianvil.json` 伴隨檔案儲存以下資訊：
- 畫布網格設定：影格尺寸、欄數、總影格數。
- 圖層階層：軌道名稱、不透明度、顯示旗標、鎖定狀態。
- 動畫標籤：名稱、起迄影格索引、播放方向（正放、倒放、乒乓）、影格時間。
- 調色盤定義：使用中色票、命名造型變體、使用中造型索引。
- 參考草圖狀態：圖片路徑、縮放、平移位移、旋轉、不透明度、圖層模式。
- 軸心點：自訂動作點、武器掛點與碰撞中心。

---

## 貢獻與鳴謝

歡迎提交程式碼貢獻、問題回報與功能建議！
1. 在 GitHub 上 Fork 本儲存庫。
2. 建立功能分支：`git checkout -b feature/my-new-feature`。
3. 提交變更：`git commit -am 'Add new pixel tool'`。
4. 推送分支：`git push origin feature/my-new-feature`。
5. 發起 Pull Request。

### 鳴謝
- 初始範例精靈 **"Cat 2D Pixel Art"** 由 **xzany** 創作（[itch.io 專案頁面](https://xzany.itch.io/cat-2d-pixel-art)）。
- 基於出色的 **[egui](https://github.com/emilk/egui)** GUI 函式庫與 **[wgpu](https://wgpu.rs/)** 圖形生態系建置。
- 介面圖示由 @fontawesome 的 **[Font Awesome Free](https://fontawesome.com)** 提供（圖示：CC BY 4.0，字型：SIL OFL 1.1，程式碼：MIT 授權）。
- 精選復古調色盤包含由 **DawnBringer**（Richard Fhager）創作的 **DB8**、**DB16** 與 **DB32**（[DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)）以及經典的 **Windows 95 (256)** 調色盤。

---

## 授權條款與免責聲明

本專案採用 **[MIT 授權條款](../LICENSE)** 釋出。您可以自由地在商業與個人遊戲開發流程中使用、修改、散佈與整合 OniAnvil。

### 免責聲明與責任限制
> [!IMPORTANT]
> **OniAnvil** 按 **「現狀」（"AS IS"）** 與 **「可用」（"AS AVAILABLE"）** 基礎**免費**提供，不附帶任何明示或默示的保證或條件。
> 
> 在任何情況下，作者、版權持有人或貢獻者均不對因使用或無法使用本軟體而導致的任何直接、間接、偶發、特殊、懲罰性或衍生性損害（包括但不限於資料遺失、檔案毀損、硬體故障、利潤損失或業務中斷）承擔責任，即使已被告知可能發生此類損害。使用本程式的全部責任與風險由您自行承擔。
