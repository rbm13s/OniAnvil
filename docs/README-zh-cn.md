<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil 徽标" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**围绕游戏就绪图集构建的像素精灵与洋葱皮（Onion-Skin）动画工作室**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-经典人体工学35套主题37种语言与崩溃恢复)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#快速开始)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=zh-cn)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 在浏览器中体验 OniAnvil (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=zh-cn)** *(⚠️ 实验性构建：可能存在 WebGL/WASM 限制与缺陷)* • **[🌐 官方文档网站](https://rbm13s.github.io/OniAnvil/zh-cn.html)**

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
**简体中文** •
[繁體中文](README-zh-tw.md) •
[日本語](README-ja.md) •
[한국어](README-ko.md)

</div>

---

## 目录

- [简介](#简介)
- [核心亮点一览](#核心亮点一览)
- [截图与视觉导览](#截图与视觉导览)
- [完整工具参考（18 个工具）](#完整工具参考18-个工具)
- [功能文档](#功能文档)
  - [1. 图集优先架构与无锁定存储](#1-图集优先架构与无锁定存储)
  - [2. 图层组、16 种混合模式、剪贴蒙版与时间轴](#2-图层组16-种混合模式剪贴蒙版与时间轴)
  - [3. 实时动画预览与全屏模式](#3-实时动画预览与全屏模式)
  - [4. 洋葱皮与过渡帧插值（中割）](#4-洋葱皮与过渡帧插值中割)
  - [5. 参考草图垫底与“将参考草图烘焙为像素画”](#5-参考草图垫底与将参考草图烘焙为像素画)
  - [6. 程序化特效与动画生成器](#6-程序化特效与动画生成器)
  - [7. 精准选区、RotSprite 与 Scale2x](#7-精准选区rotsprite-与-scale2x)
  - [8. 像素滤镜、实时特效与实验性触控笔菜单](#8-像素滤镜实时特效与实验性触控笔菜单)
  - [9. 调色板管理、角色皮肤与色阶渐变](#9-调色板管理角色皮肤与色阶渐变)
  - [10. 智能图集打包、.aseprite 双向兼容与游戏引擎导出](#10-智能图集打包aseprite-双向兼容与游戏引擎导出)
  - [11. 经典人体工学、35 套主题、37 种语言与崩溃恢复](#11-经典人体工学35套主题37种语言与崩溃恢复)
  - [12. 瓦片地图与瓦片集工作室](#12-瓦片地图与瓦片集工作室)
  - [13. 内置桌面端 MCP 服务器（40 个 AI 代理工具与 PNG 视觉）](#13-内置桌面端-mcp-服务器40-个-ai-代理工具与-png-视觉)
- [操作与快捷键](#操作与快捷键)
- [快速开始](#快速开始)
  - [独立二进制包](#独立二进制包)
  - [从源码编译](#从源码编译)
- [文件格式与伴随架构](#文件格式与伴随架构)
- [贡献与致谢](#贡献与致谢)
- [许可证](#许可证与免责声明)

---

## 简介

**OniAnvil**（*源自 **Oni**on-Skinning 洋葱皮 + **Anvil** 精灵锻造台*）是一款使用 Rust 编写的快速、开源像素画与精灵动画工作室。它通过硬件加速（`wgpu`）在 Windows、Linux 和 macOS Universal 上原生运行，同时也支持通过 WebAssembly（`glow`）在现代浏览器中免安装运行。

大多数精灵编辑器将动画视为孤立的图层，导出到游戏引擎前必须先合并、切片再重新打包。**OniAnvil 采用图集优先架构：**精灵表纹理（`atlas_rgba`）始终是唯一的真实数据源。动画帧、图层组、混合模式、动画标签、九宫格边距以及游戏动作点始终与图集保持实时同步。

## 核心亮点一览

- **经典、无干扰界面**：熟悉的工作区布局（左侧 18 个图标优先工具、中央画布、右侧实时预览与调色板、底部多轨时间轴）、<kbd>Tab</kbd> 专注模式、可搜索**命令面板**以及带冲突检测的完整快捷键重绑定。
- **极速、轻量、全平台**：Rust 原生瞬时启动、增量像素完美（Pixel-Perfect）绘制、支持 **Windows / Linux（`.tar.gz` 与 `.deb`）/ macOS Universal / 浏览器（WASM）**、**37 种原生语言**以及 **35 套通过 WCAG AA 对比度校验的主题**。
- **洋葱皮与过渡帧插值**：多帧重影（前后帧独立着色、不透明度衰减、首尾循环），搭配 **4 种帧插值算法**（*像素流*、*刚体连贯运动*、*抖动变形*、*交叉溶解*）。
- **参考垫底与灵活草图栅格化**：临摹 PNG/JPEG/WebP 参考图（`1:1 像素`、缩放、旋转、不透明度），或使用 **7 种采样模式**、**10 种抖动算法**和色度键（Chroma Key）背景抠除将概念图/AI 原画直接烘焙为锐利像素精灵。
- **程序化特效、2.5D 光照与物理生成器**：无缝循环**火焰 / 特效生成器**（支持动作点追踪）、**布料物理特效**、**2.5D 光照与材质引擎**（可绘制深度/发光/倾斜贴图与最多 4 盏吸附调色板的彩色光源）、**精灵碰撞物理粒子**、**风格化像素文字**、**斩击弧线**、*受击闪白*、*残影*、*自动待机*、*色彩循环*、*地面阴影*，以及带实时预览的**循环偏移（Offset Canvas with Wrap）**。
- **瓦片地图与瓦片集工作室**：像素图层与瓦片地图双向转换，在 `瓦片` / `像素` 模式间切换（编辑瓦片像素实时更新地图中全部实例），支持瓦片笔刷翻转/旋转（`水平`/`垂直`/`90°`）、瓦片去重（支持对称匹配的`合并重复项`、`移除未使用项`）以及瓦片集图块表或 JSON 导出。
- **专业图层栈、`.aseprite` 双向兼容与 WebM 导出**：嵌套**图层组**、**16 种混合模式**、**剪贴蒙版**、逐帧**单元格不透明度**、二进制 `.aseprite` / `.ase` **导入与导出**、纯 Rust **WebM 视频导出**、智能图集去重、Godot `.tres`、`APNG`、`GIF`、`.ico`/`.cur` 和批量 `.zip` 导出。
- **内置桌面端 MCP 服务器（40 个 AI 工具）**：本地 `127.0.0.1:7842/mcp` Model Context Protocol 服务器，提供 **40 个工具**、**PNG 视觉**、后台桥接、可选 Bearer 令牌认证以及完整 Undo/Redo，让 AI 代理（Claude、Cursor、Antigravity）安全地查看、绘制、制作动画并导出精灵。
- **内置安全机制**：无阻塞 **45 秒后台自动保存**与崩溃恢复、原子化 `.png` + `.onianvil.json` 写入、多标签页文档以及**可视化历史记录**撤销/重做。

---

## 截图与视觉导览

> 🎬 **在线观看视频演示：** 全部 8 个工作流、工具与生成器演示的交互式 HTML5 播放器位于 **[rbm13s.github.io/OniAnvil/zh-cn.html#videos](https://rbm13s.github.io/OniAnvil/zh-cn.html#videos)**（或直接查看 [`video/`](video) 目录）：
> [工作流与洋葱皮](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [草图烘焙为像素画](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [过渡帧插值](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [火焰特效](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [斩击弧线](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [程序化动画](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 平铺与对称](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [贝塞尔曲线](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. 主画布与工作室工作区
*高性能像素工作区，具备硬件加速视口、多轨时间轴、实时动画预览、调色板色块以及精准工具栏。*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil 主工作区深色主题" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil 主工作区浅色主题" width="950" />
</p>

<br/><br/>

### 2. 多轨动画时间轴
*非线性多轨时间轴，支持堆叠图层轨（`V1, V2...`）、链接帧实例（`🔗`）、停留时长倍率以及带颜色标记的命名动画标签。*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil 多轨时间轴" width="950" />
</p>

<br/><br/>

### 3. 精准工具与上下文操作栏
*完整的 18 工具绘图套件，支持图标优先的单列与双列停靠模式（`34×28` 图标按钮带悬停提示），搭配简洁的上下文工具栏（画笔尺寸、像素完美、锁定 Alpha、对称绘制及视图切换）。*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil 上下文工具栏" width="750" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 双列工具面板" />
</p>

<br/><br/>

### 4. 实时动画预览与全屏预览
*独立实时播放面板，支持标签过滤、倒放/乒乓模式、可变帧率、缩放/滚动测试以及裁剪的**全屏预览**弹窗（`适应` / 缩放）。*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil 实时预览" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil 实时预览缩放" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="全屏精灵预览" />
</p>

<br/><br/>

### 5. 调色板管理、换色与色阶渐变
*完善的色彩引擎，提供前景色/背景色块、自动两点色阶渐变生成以及命名调色板皮肤切换。*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil 调色板与换肤" />
</p>

<br/><br/>

### 6. 参考草图临摹与高级“将草图烘焙为像素画”
*将概念草图或照片作为垫底/覆盖层加载，支持变换控制、调色板吸附智能取色以及多帧洋葱皮重影。*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil 参考草图与洋葱皮" />
</p>

<br/>

#### 将参考草图烘焙为像素画（概念图与 AI 原画栅格化工具）
*将参考草图或 AI 原画直接转换为锐利像素精灵：支持 **7 种精准采样算法**（主色优先、中位数、对比度优先、最大色度、高斯、区域平均、中心点）、**10 种抖动模式**（Bayer 2×2/4×4/8×8、Floyd-Steinberg、Atkinson、Burkes、Sierra Lite、Stucki、蓝噪声、扫描线）并附带轮廓边缘保护，以及色度键（Chroma Key）背景抠除（同时支持像素化结果与原图采样）。*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="草图烘焙弹窗" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="草图烘焙实时预览" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="7 种采样模式" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 种抖动模式" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="背景抠除与色彩微调" />
</p>

<br/><br/>

### 7. 轴心点与碰撞动作点
*通过交互式画布手柄定义精灵原点中心及自定义命名游戏动作点（武器挂点、弹道发射口、头部、脚步等）。*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil 轴心点与动作点" />
</p>

<br/><br/>

### 8. 精灵表切片器、九宫格缩放与交互式九宫格预览
*自动精灵边界检测切片、九宫格 UI 边距配置，以及带一键 JSON 复制的交互式九宫格拉伸预览。*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil 精灵表切片器" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 九宫格边距编辑器" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="交互式九宫格预览" />
</p>

<br/><br/>

### 9. 实时图像特效与像素滤镜（带实时预览）
*所有特效弹窗均支持画布实时预览、交互式吸管、曲线/色调分离/去饱和/去斑像素滤镜以及无损取消。*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="像素滤镜" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="轮廓描边生成器" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="替换颜色" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="色相饱和度对比度" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="卷积矩阵滤镜" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="重映射到调色板" />
</p>

<br/><br/>

### 10. 程序化特效与动画生成器
*生成带动作点追踪的无缝循环火焰/烟雾/等离子特效、受击闪白 / 残影 / 自动待机 / 色彩循环 / 地面阴影、斩击弧线，以及带实时预览的循环偏移画布。*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="火焰 / 特效生成器" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="程序化动画生成器" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="斩击弧线生成器" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="循环偏移画布" />
</p>

<br/><br/>

### 11. 画布网格与背景模式
*在像素网格、图块网格、深色棋盘格、浅色棋盘格和自定义纯色背景之间无缝切换。*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="像素网格与深色棋盘格" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="浅色棋盘格" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="自定义纯色背景" />
</p>

<br/><br/>

### 12. 新建项目向导
*在创建项目时配置画布尺寸、帧数、列网格布局，并从 20 多种经典复古调色板中任选其一。*
<p align="center">
  <img src="screenshots/new_project.png" alt="新建项目向导" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="新建项目调色板" />
</p>

<br/><br/>

### 13. 35 套经典复古与现代主题
*包含 DaisyUI 风格可视化色点预览、紧凑可滚动下拉菜单、工作室深色/浅色、CRT 琥珀/绿色/青色荧光屏、经典主机（PlayStation 1、Game Boy、SNES、Dreamcast、Mega Drive）以及设计师主题。*
<p align="center">
  <img src="screenshots/themes.png" alt="主题菜单" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT 琥珀主题" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX 主题" />
</p>

<br/><br/>

### 14. 菜单系统、命令面板与可配置快捷键
*图标对齐的紧凑顶部菜单（`文件`、`编辑`、`选择`、`滤镜`、`触控笔`、`生成`、`视图`、`语言`、`帮助`）、可搜索命令面板、带冲突保护的完整快捷键自定义，以及单屏分组快捷键速查表。*
<p align="center">
  <img src="screenshots/file_menu.png" alt="文件菜单" />
  <img src="screenshots/edit_menu.png" alt="编辑菜单" />
  <img src="screenshots/select_menu.png" alt="选择菜单" />
  <img src="screenshots/filters_menu.png" alt="滤镜菜单" />
  <img src="screenshots/pen_menu.png" alt="触控笔菜单（实验性）" />
  <img src="screenshots/generate_menu.png" alt="生成菜单" />
  <img src="screenshots/view_menu.png" alt="视图菜单" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="命令面板" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="配置快捷键" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="快捷键帮助窗口" />
</p>

<br/><br/>

### 15. 九宫格画布尺寸调整（锚点锁定）
*交互式 9 点方向锚点网格（<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>），可将像素内容固定在任意象限或中心进行画布扩展或裁剪。*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="九宫格画布尺寸调整弹窗" />
</p>

<br/><br/>

### 16. 动画过渡帧插值与运动合成
*使用 4 种专用运动算法（像素流矢量位移、刚体连贯运动聚类追踪、抖动变形、交叉溶解）合成过渡帧，支持实时播放预览。*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="过渡帧生成器弹窗" />
</p>

</div>

---

## 完整工具参考（18 个工具）

OniAnvil 内置 18 个精准绘图、画笔、几何形状、选区与元数据工具。图标基于开源的 **Font Awesome Free** 图标库渲染 *（图标：CC BY 4.0，字体：SIL OFL 1.1）*。

| 工具 | 图标 | 快捷键 | 画笔尺寸 | 像素完美 | 说明 |
|:---|:---:|:---:|:---:|:---:|:---|
| **铅笔** | ✏️ | <kbd>B</kbd> | 1..32 px | 是 | 核心绘图工具，支持增量**像素完美**拐角清理、选区自定义图章画笔（<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>）及图章旋转。 |
| **橡皮擦** | 🧹 | <kbd>E</kbd> | 1..32 px | 是 | 将像素擦除为透明（`[0, 0, 0, 0]`），1px 下支持像素完美及右键颜色替换。 |
| **吸管** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | 否 | 左键采样前景色，右键采样背景色，支持画布、图层及参考草图取色。 |
| **油漆桶** | 🪣 | <kbd>G</kbd> | 无 | 否 | 基于队列的 BFS 区域填充，支持可调颜色容差（`0..=255`）及选区限制。 |
| **渐变** | 🌈 | <kbd>G</kbd> *(切换)* | 无 | 否 | 在前景色与背景色之间创建线性、径向或角度渐变，内置预设及 Bayer/抖动选项。 |
| **直线** | 📏 | <kbd>L</kbd> | 1..16 px | 否 | Bresenham 直线工具，带实时拖动预览及 <kbd>Shift</kbd> 45°/90° 角度锁定。 |
| **曲线** | 〰️ | <kbd>C</kbd> | 1..16 px | 是 | 三点二次贝塞尔曲线（1px 下支持像素完美）。 |
| **矩形** | ⬜ | <kbd>U</kbd> | 1..16 px | 否 | 描边或实心矩形。按住 <kbd>Shift</kbd> 绘制 1:1 正方形。 |
| **椭圆** | ⭕ | <kbd>O</kbd> | 1..16 px | 否 | 中点椭圆与正圆绘制。按住 <kbd>Shift</kbd> 绘制正圆。 |
| **抖动笔刷** | 🏁 | <kbd>D</kbd> | 1..32 px | 否 | 使用前景色与背景色交替绘制棋盘格抖动矩阵图案。 |
| **明暗着色** | 🌓 | <kbd>S</kbd> | 1..32 px | 否 | 沿当前调色板色阶进行增量减淡（提亮）和加深（变暗）着色。 |
| **喷枪** | 💨 | <kbd>Y</kbd> | 1..32 px | 否 | 可调密度与半径的随机像素喷洒画笔，支持平铺边界环绕。 |
| **涂抹** | 👆 | <kbd>K</kbd> | 1..32 px | 否 | 预乘 Alpha 安全的像素涂抹，柔和混色且不产生暗边光晕。 |
| **散布** | ✨ | <kbd>J</kbd> | 1..32 px | 否 | 沿笔触随机散布画笔斑点或自定义选区图章，支持抖动与旋转。 |
| **矩形选择** | ⬚ | <kbd>M</kbd> | 无 | 否 | 带蚂蚁线动画的矩形选区，支持添加/减去/交集修饰键及拖动移动。 |
| **套索选择** | ➰ | <kbd>Q</kbd> | 无 | 否 | 自由手绘多边形套索，采用非零环绕扫描线填充，完美处理自交环路。 |
| **魔棒工具** | 🪄 | <kbd>W</kbd> | 无 | 否 | 选择连续或全局相同颜色像素，支持可调 RGB 容差。 |
| **轴心与动作点** | 🎯 | <kbd>P</kbd> | 无 | 否 | 交互式放置精灵原点（`0..=fw`, `0..=fh`）与命名游戏动作点（`weapon`、`head`、`emitter` 等）。 |

---

## 功能文档

### 1. 图集优先架构与无锁定存储

在 OniAnvil 中，主纹理图集（`atlas_rgba`）直接对应游戏引擎加载的真实精灵表纹理：
- **帧模式（`1`）**：专注编辑单个活动动画帧，同时即时更新其在图集中的单元格。
- **图集模式（`2`）**：显示完整精灵表网格，便于全局对齐检查与批量修改。
- **双文件伴随存储**：项目保存为标准的无损 `.png` 精灵表外加轻量的 `.onianvil.json` 伴随文件，用于存储图层组、混合模式、动画标签、停留倍率、轴心点、九宫格边距及调色板皮肤。
- **九宫格画布尺寸调整、重构网格与自动裁剪**：通过 9 个方向锚点扩展或裁剪画布（<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>），在 `编辑` 菜单中重构网格尺寸或自动裁剪多余空白边距。

### 2. 图层组、16 种混合模式、剪贴蒙版与时间轴

底部时间轴将非线性编辑（NLE）多轨帧管理与专业合成控制融为一体：
- **图层组与层级**：通过缩进/移出按钮将图层整理进可折叠的图层组文件夹。
- **16 种混合模式、剪贴蒙版与单元格不透明度**：支持正常、正片叠底、滤色、叠加、变暗、变亮、颜色减淡、颜色加深、强光、柔光、差值、排除、色相、饱和度、颜色与明度混合模式；支持向下剪贴蒙版；无需复制轨道即可调节逐帧单元格不透明度。
- **轨道与帧控制**：可见性、编辑锁定、向下合并、停留倍率（`2×`、`3×`）、链接帧实例（`🔗`）、彩色动画标签（`idle`、`walk`、`attack`）以及正放 / 倒放 / 乒乓播放（`1..=120` FPS）。

### 3. 实时动画预览与全屏模式

- **实时预览面板**：独立于画布缩放/平移实时播放动画，支持标签过滤、变速播放、缩放/滚动控制及同步视口背景（深/浅棋盘格、自定义纯色或品红 `#FF00FF`）。
- **全屏精灵预览**：无干扰全屏预览弹窗，支持 `适应` / 缩放倍率，用于检查剪影与动画节奏。

### 4. 洋葱皮与过渡帧插值（中割）

- **高级洋葱皮**：前后帧独立着色、可调不透明度衰减曲线、首尾帧循环环绕以及 <kbd>Space</kbd> 快速透视。
- **过渡帧插值（实验性）**：使用 **4 种运动算法**在两个关键帧之间合成过渡帧：
  - **像素流**（矢量位移轨迹），
  - **连贯运动**（保持完整剪影的刚体聚类追踪），
  - **抖动变形**（有序 Bayer 过渡），
  - **交叉溶解**（平滑 Alpha 混合），
  支持双向 / 正向 / 反向流动模式、仅当前图层或全部图层范围以及实时播放预览。

### 5. 参考草图垫底与“将参考草图烘焙为像素画”

- **参考图层**：将 PNG、JPEG 或 WebP 参考图作为垫底或覆盖层加载，支持缩放、偏移、旋转、不透明度、`1:1 像素` 切换以及调色板吸附吸管取色。
- **将参考草图烘焙为像素画**：使用 **7 种采样模式**（*主色*、*中位数*、*对比度优先*、*最大色度*、*高斯*、*区域平均*、*中心点*）、带轮廓边缘保护的 **10 种抖动算法**（*Bayer 2×2/4×4/8×8*、*Floyd-Steinberg*、*Atkinson*、*Burkes*、*Sierra Lite*、*Stucki*、*蓝噪声*、*扫描线*）、色度键背景抠除（支持在原图或像素化结果上进行泛洪或全局抠除）以及对比度/饱和度微调，将概念画或 AI 图像转换为锐利像素精灵。

### 6. 程序化特效与动画生成器

- **火焰 / 特效生成器**：内置预设、抖动、风力/湍流滑块、`动作点` 发射器追踪以及一键烘焙至新图层的无缝循环火焰、烟雾与等离子效果。
- **布料物理特效（Cloth Physics FX）**：内置 5 套预设、可在预览图上直接交互式放置固定钉、风力/波浪/阵风物理模拟、动态褶皱着色、调色板吸附，以及无缝 `4/6/8/12/16` 帧循环烘焙，轻松制作披风、旗帜、条幅、头发与裙摆动画。
- **2.5D 光照与材质引擎**：自动倒角与可绘制深度/浮雕/倾斜贴图（`凸起`、`平坦`、`凹陷`、`发光`、`倾斜`），支持最多 **4 盏可拖拽彩色光源**（严格量化至当前调色板）、5 种程序化微浮雕材质（`石材`、`金属`、`木材`、`砖墙`、`鳞片`），以及 `静态 / 环绕 / 扫光 / 脉冲` 无缝动态光循环烘焙。
- **精灵碰撞物理粒子生成器**：内置 6 套预设（`火花`、`雨滴`、`雪花`、`尘埃`、`史莱姆`、`余烬`）、4 种发射器（`点`、`线`、`圆`、`精灵边缘`）、针对不透明精灵轮廓与地面的子步长像素碰撞及表面法线反弹、三色生命周期渐变、调色板吸附与无缝循环烘焙。
- **风格化像素文字**：内置 3 款纯 Rust 像素完美位图字体（支持完整拉丁文与西里尔文的 `Classic 5×7`、`Compact 3×5`、`Bold 7×7`）、5 套风格预设（`街机金字`、`RPG 对话`、`赛博霓虹`、`伤害跳字`、`石刻浮雕`）、带 Bayer 2×2 抖动的渐变、描边、投影以及可选波浪动画。
- **程序化动画生成器**：直接向图集生成 *受击闪白*、*残影*、*自动待机*、*色彩循环* 和 *地面阴影* 动画。
- **斩击弧线生成器**：合成近战武器挥砍弧线，可自定义扫掠角度、粗细与衰减。
- **循环偏移画布**：带实时预览的水平/垂直循环像素偏移，轻松制作无缝平铺纹理。

### 7. 精准选区、RotSprite 与 Scale2x

- **选区套件**：矩形选框、非零环绕扫描线多边形套索、魔棒、扩展 / 收缩 / 边框（圆形、方形、菱形）、反选、清除以及跨帧系统剪贴板复制/剪切/粘贴。
- **像素安全变换**：基于 **RotSprite** 或最近邻的任意角度旋转（<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>）以及无模糊的 **Scale2x** 放大。
- **画布人体工学**：锁定 Alpha、临时水平翻转视图（<kbd>Alt</kbd>+<kbd>F</kbd>）、标尺与参考线（<kbd>Ctrl</kbd>+<kbd>R</kbd>），以及 **8 向 / 对角对称**搭配 `3×3`、水平、垂直无缝平铺绘制。

### 8. 像素滤镜、实时特效与实验性触控笔菜单

- **像素滤镜**：曲线（RGB 及 R/G/B 通道）、色调分离、去饱和（Rec.709 亮度）与去斑，均带实时画布预览。
- **实时特效**：带画布/调色板吸管的替换颜色（<kbd>Shift</kbd>+<kbd>R</kbd>）、HSV 色彩调整（<kbd>Ctrl</kbd>+<kbd>U</kbd>）、自动轮廓生成器（外描边/内描边、圆形/方形/菱形连接）、3×3 卷积核（模糊、锐化、边缘检测、浮雕）以及一键清理孤立像素。
- **触控笔菜单（实验性）**：独立顶部菜单，集中管理数位板压感动态（尺寸 / 不透明度）、画笔防抖滑块与数值输入以及画笔预设。

### 9. 调色板管理、角色皮肤与色阶渐变

- **25+ 内置调色板**：DawnBringer（DB8、DB16、DB32）、Windows 95、Game Boy、PICO-8、C64、NES、Endesga 32、Solarized、Sweetie 16 等。
- **导入与导出**：支持 `.gpl`、`.pal`、`.hex`、Adobe Color Table（`.act`）以及 `.png` 色卡。
- **角色皮肤（换色方案）与色阶**：定义命名皮肤（默认、黄金、暗影等）实现全图集即时换色、带抖动的重映射到调色板，以及自动两点色阶渐变生成。

### 10. 智能图集打包、.aseprite 双向兼容与游戏引擎导出

- **智能图集打包器**：裁剪空白边距、2 的幂（POT）尺寸对齐、边缘像素拉伸（消除纹理渗色）、**跳过空帧**以及**相同帧去重存储**并精确重映射标签与切片。
- **二进制 `.aseprite` / `.ase` 导入与导出**：完整支持图层、图层组、链接帧、混合模式、帧时长、标签与切片（8 位索引色及 RGBA）。
- **引擎与资产导出**：纯 Rust **WebM 视频导出**（带画质/缩放/FPS 预设的 `.webm` VP8 编码器）、Godot 4 `SpriteFrames`（`.tres`）、标准精灵表 JSON、动态 `GIF`（支持背景清除）、动态 `APNG`、Windows `.ico` / `.cur`（含轴心点热点）、PNG 序列 `.zip` 以及按动画标签、图层或九宫格切片**批量导出（.zip）**。
- **精灵表切片器与交互式九宫格**：从原始图集自动识别帧边界，并通过一键 JSON 导出测试可缩放的九宫格 UI 控件。

### 11. 经典人体工学、35 套主题、37 种语言与崩溃恢复

- **命令面板与自定义快捷键**：通过命令面板搜索任意操作，带冲突保护地重绑定快捷键，并在单屏分组快捷键总览窗口（<kbd>F1</kbd>）中查看所有绑定。
- **专注模式与多标签页**：使用 <kbd>Tab</kbd> 隐藏所有面板，在标签页中同时处理多个项目，并从启动页或 `文件 → 打开最近项目` 快速访问历史文件。
- **35 套主题与 37 种语言**：工作室深色/浅色、系统主题（自动同步浅色时间轴）、CRT 终端以及复古主机/PC 主题——全部通过 WCAG AA 对比度检查——并提供 **37 种语言的完整原生界面翻译**。
- **自动保存与可视化历史**：45 秒无阻塞后台自动保存与崩溃恢复、原子化伴随写入以及可视化历史记录撤销/重做。

### 12. 瓦片地图与瓦片集工作室

- **双向图层转换**：将任意像素图层转换为 `8×8`、`16×16`、`24×24` 或 `32×32` 瓦片地图，并支持带完整 Undo 的一键烘焙回像素（当前图层或新建图层）。
- **实时同步的 `瓦片` 与 `像素` 模式**：在 `瓦片模式` 下支持 `水平翻转`、`垂直翻转` 与 `旋转 90°` 放置、擦除和吸取瓦片；在 `像素模式` 下直接绘制单个瓦片的像素，整张地图上的所有实例即时同步更新。
- **瓦片集优化与导出**：通过**合并重复项**去重（可选匹配翻转/旋转对称瓦片）、通过**移除未使用项**清理冗余瓦片、复制紧凑的 **Tilemap JSON**，或将优化后的**瓦片集图块表**烘焙到新图层。

### 13. 内置桌面端 MCP 服务器（40 个 AI 代理工具与 PNG 视觉）

OniAnvil 桌面版内置本地 **Model Context Protocol (MCP)** 服务器（`帮助 → MCP 服务器 (AI 代理)...`），使 AI 编程与美术代理（Claude、Cursor、Antigravity 以及任意 MCP 客户端）能够安全地检查、绘制、制作动画、应用滤镜并导出已打开的精灵项目。

- **本地优先且安全**：严格绑定于 `127.0.0.1:7842/mcp`（Streamable HTTP + JSON-RPC 2.0，`GET /health`），默认关闭，支持可选 **Bearer 令牌**认证，实时显示**最近代理活动**审计日志，提供一键**复制 MCP 配置 JSON** 按钮，运行后台桥接以确保窗口未聚焦时代理仍可正常工作，并将每个修改类工具纳入完整 **Undo/Redo** 栈。

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| 分类 | 数量 | 已实现的 MCP 工具 |
|:---|:---:|:---|
| **项目、导航与历史** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **视觉与像素检查** | 3 | `render_frame_png` *（base64 PNG 图像内容）*, `render_spritesheet_png` *（base64 PNG 图集）*, `get_frame_pixels` |
| **绘图图元与像素网格** | 6 | `set_pixels`, `draw_pixel_grid` *（ASCII 调色板像素画）*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **帧操作与变换** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **图层与混合** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *（可见性、不透明度、混合模式、锁定）*, `move_layer`, `merge_layer_down` |
| **调色板** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **滤镜、程序化特效与插值** | 3 | `apply_filter` *（outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray）*, `run_proc_anim` *（hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling）*, `generate_inbetween` |
| **轴心点、挂点与导出** | 3 | `set_pivot`, `set_action_point`, `export_asset` *（png, gif, apng, webm, aseprite, godot_tres, json）* |

---

## 操作与快捷键

> [!NOTE]
> 在 macOS 上，下方标注 **<kbd>Ctrl</kbd>** 的位置请使用 **<kbd>Command (⌘)</kbd>**。

| 快捷键 | 工具 / 操作 | 说明 |
|:---|:---|:---|
| <kbd>B</kbd> | **铅笔** | 1px 精准绘制，支持像素完美模式 |
| <kbd>E</kbd> | **橡皮擦** | 将像素擦除为透明 |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **吸管** | 从画布像素或参考草图采样颜色 |
| <kbd>G</kbd> | **油漆桶 / 渐变** | 在油漆桶填充与抖动渐变之间切换 |
| <kbd>L</kbd> | **直线** | 带实时预览和 Shift 角度吸附的直线绘制 |
| <kbd>C</kbd> | **曲线** | 三点二次贝塞尔曲线工具 |
| <kbd>U</kbd> | **矩形** | 几何矩形与正方形描边/填充 |
| <kbd>O</kbd> | **椭圆** | 几何椭圆与正圆描边/填充 |
| <kbd>D</kbd> | **抖动笔刷** | 绘制棋盘格抖动矩阵图案 |
| <kbd>S</kbd> | **明暗着色** | 沿调色板色阶增量提亮 / 变暗 |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **喷枪 / 涂抹 / 散布** | 纹理喷洒、预乘涂抹与自定义图章散布 |
| <kbd>M</kbd> | **矩形选择** | 带蚂蚁线边框的矩形区域选择 |
| <kbd>Q</kbd> | **套索选择** | 自由手绘实心多边形选区 |
| <kbd>W</kbd> | **魔棒工具** | 选择连续相同颜色区域 |
| <kbd>P</kbd> | **轴心点** | 设置精灵原点与动作点 |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **专注模式 / 翻转视图** | 隐藏侧边面板（<kbd>Tab</kbd>）或水平镜像画布视图（<kbd>Alt</kbd>+<kbd>F</kbd>） |
| <kbd>X</kbd> | **交换颜色** | 交换前景色与背景色 |
| <kbd>[</kbd> / <kbd>]</kbd> | **画笔尺寸** | 减小 / 增大画笔尺寸（`1..=32`） |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **复制** | 复制选中像素到系统剪贴板 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **剪切** | 剪切选中像素到系统剪贴板 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **粘贴** | 将剪贴板像素粘贴到当前活动帧 |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **清除** | 清除活动选区内的像素 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **全选** | 选中当前活动帧中的所有像素 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **取消选择** | 清除当前选区蒙版 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **反选** | 反转当前选区蒙版 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **复制帧** | 在时间轴中复制当前活动帧 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **画布尺寸** | 打开九宫格画布尺寸调整与锚点锁定弹窗 |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **播放 / 暂停** | 切换时间轴动画播放 |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **替换颜色** | 打开带实时预览的替换颜色弹窗 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **色彩调整** | 打开 HSV 色相 / 饱和度 / 对比度弹窗 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **自由旋转** | 打开任意角度旋转弹窗（RotSprite） |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **撤销** | 撤销上一次画布笔触或工具操作 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **重做** | 重做此前撤销的操作 |
| <kbd>Space</kbd> + 拖动 / 鼠标中键 | **平移画布** | 在画布坐标系中平滑无限平移 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + 滚轮 / <kbd>+</kbd> / <kbd>-</kbd> | **缩放** | 以鼠标光标为中心的像素级锐利缩放 |
| <kbd>1</kbd> / <kbd>2</kbd> | **视图模式** | 在帧视图（<kbd>1</kbd>）与图集视图（<kbd>2</kbd>）之间切换 |
| <kbd>F</kbd> | **适应画布** | 自动将活动帧居中适应工作区 |
| <kbd>F1</kbd> | **帮助** | 打开快捷键参考弹窗 |

---

## 快速开始

### 独立二进制包

从 **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** 下载预编译的独立二进制文件，或通过 **[itch.io](https://rbm13s.itch.io/onianvil)** 安装：

- **Windows**：下载 `OniAnvil-1.5.0-windows-x86_64.zip`，解压后双击 `OniAnvil.exe`。
- **Linux**：下载 `OniAnvil-1.5.0-linux-x86_64.tar.gz`（便携版）或安装 Debian/Ubuntu 安装包 `onianvil_1.5.0_amd64.deb`：
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**：下载 `OniAnvil-1.5.0-macos-universal.zip`，解压后将 `OniAnvil.app` 拖入“应用程序”文件夹。通用二进制包原生支持 Apple Silicon（M1/M2/M3/M4）和 Intel Mac。
- **Web**：无需安装，直接在浏览器中运行：**[启动 WebAssembly 应用](https://rbm13s.github.io/OniAnvil/app/?lang=zh-cn)**。
  > [!WARNING]
  > WebAssembly（浏览器）版本处于 **实验性** 状态。受限于浏览器沙盒机制、WebGL/WebGPU 差异以及剪贴板权限限制，与原生桌面版本相比可能会遇到轻微图形异常或性能瓶颈。正式生产工作强烈建议使用原生桌面版本。

---

### 从源码编译

#### 环境准备
- **Rust 工具链**：通过 [rustup.rs](https://rustup.rs/) 安装 Rust（推荐 1.88+）：
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux 编译依赖**（Debian/Ubuntu）：
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. 编译并运行原生桌面版本
```bash
# 克隆仓库
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# 运行测试套件
cargo test

# 编译并运行优化后的发布版本
cargo run --release
```

#### 2. 编译 WebAssembly 版本（通过 Trunk）
```bash
# 安装 wasm32 编译目标与 Trunk 构建工具
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# 启动带热重载的本地开发服务器
trunk serve

# 构建优化后的发布文件到 docs/app/
./build_wasm.sh        # Linux/macOS
./build_wasm.ps1       # Windows PowerShell
```

---

## 文件格式与伴随架构

OniAnvil 拒绝专有二进制锁定格式。每个项目由两个清晰、可进行版本控制的文件组成：

```
my_character/
├── my_character.png            # 标准 PNG 精灵表图集（可在任何引擎或看图软件中打开）
└── my_character.onianvil.json   # 伴随元数据文件
```

`.onianvil.json` 伴随文件存储以下信息：
- 画布网格配置：帧尺寸、列数、总帧数。
- 图层层级：轨道名称、不透明度、可见性标记、锁定状态。
- 动画标签：名称、起止帧索引、播放方向（正放、倒放、乒乓）、帧时长。
- 调色板定义：当前色板、命名皮肤变体、活动皮肤索引。
- 参考草图状态：图片路径、缩放、平移偏移、旋转、不透明度、图层模式。
- 轴心点：自定义动作点、武器挂点与碰撞中心。

---

## 贡献与致谢

欢迎提交代码贡献、问题反馈与功能建议！
1. 在 GitHub 上 Fork 本仓库。
2. 创建特性分支：`git checkout -b feature/my-new-feature`。
3. 提交更改：`git commit -am 'Add new pixel tool'`。
4. 推送分支：`git push origin feature/my-new-feature`。
5. 发起 Pull Request。

### 致谢
- 初始示例精灵 **"Cat 2D Pixel Art"** 由 **xzany** 创作（[itch.io 项目主页](https://xzany.itch.io/cat-2d-pixel-art)）。
- 基于出色的 **[egui](https://github.com/emilk/egui)** GUI 库与 **[wgpu](https://wgpu.rs/)** 图形生态构建。
- 界面图标由 @fontawesome 的 **[Font Awesome Free](https://fontawesome.com)** 提供（图标：CC BY 4.0，字体：SIL OFL 1.1，代码：MIT 许可证）。
- 内置精选复古调色板包含由 **DawnBringer**（Richard Fhager）创作的 **DB8**、**DB16** 与 **DB32**（[DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)）以及经典的 **Windows 95 (256)** 调色板。

---

## 许可证与免责声明

本项目基于 **[MIT 许可证](../LICENSE)** 开源。您可以自由地在商业和个人游戏开发管线中使用、修改、分发和集成 OniAnvil。

### 免责声明与责任限制
> [!IMPORTANT]
> **OniAnvil** 按 **“现状”（"AS IS"）** 和 **“可用”（"AS AVAILABLE"）** 基础**免费**分发，不附带任何明示或暗示的担保或条件。
> 
> 在任何情况下，作者、版权持有人或贡献者均不对因使用或无法使用本软件而导致的任何直接、间接、偶然、特殊、惩罚性或后果性损害（包括但不限于数据丢失、文件损坏、硬件故障、利润损失或业务中断）承担责任，即使已被告知可能发生此类损害。使用本程序的全部责任和风险由您自行承担。
